#include <stdint.h>
#include <math.h>
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef struct {
    void *data;
    const int64_t *shape;
    const int64_t *strides;
    const char *pattern;
    int64_t rank;
    int64_t element_count;
    int32_t dtype;
    int32_t storage;
    int64_t *indices;
    int64_t *indptr;
    int64_t nnz;
} jkt_tensor_desc;

typedef struct jkt_arena jkt_arena;
typedef void (*jkt_object_destructor)(void *);

typedef struct jkt_tensor_allocation_header {
    uint64_t magic;
    uint64_t ref_count;
    uint64_t byte_size;
    struct jkt_tensor_allocation_header *next;
    jkt_arena *arena;
} jkt_tensor_allocation_header;

typedef struct jkt_object_allocation_header {
    uint64_t magic;
    uint64_t ref_count;
    uint64_t byte_size;
    const char *type_name;
    jkt_object_destructor destructor;
} jkt_object_allocation_header;

struct jkt_arena {
    jkt_tensor_allocation_header *free_list;
    uint64_t cached_blocks;
    uint64_t cached_bytes;
    uint64_t system_allocations;
    uint64_t system_frees;
    uint64_t reuse_count;
};

enum {
    JKT_DTYPE_I8 = 1,
    JKT_DTYPE_I16 = 2,
    JKT_DTYPE_I32 = 3,
    JKT_DTYPE_I64 = 4,
    JKT_DTYPE_U8 = 5,
    JKT_DTYPE_U16 = 6,
    JKT_DTYPE_U32 = 7,
    JKT_DTYPE_U64 = 8,
    JKT_DTYPE_F32 = 9,
    JKT_DTYPE_F64 = 10,
    JKT_DTYPE_I4 = 11,
    JKT_DTYPE_F4 = 12,
    JKT_DTYPE_F8 = 13,
    JKT_DTYPE_F16 = 14,
};

enum {
    JKT_STORAGE_DENSE = 0,
    JKT_STORAGE_SPARSE = 1,
    JKT_STORAGE_SPARSE_DEBUG = 2,
};

#define JKT_TENSOR_ALLOCATION_MAGIC 0x4a4b54454d535431ULL
#define JKT_OBJECT_ALLOCATION_MAGIC 0x4a4b54454f424a31ULL

static uint64_t jkt_tensor_total_allocations = 0;
static uint64_t jkt_tensor_total_frees = 0;
static uint64_t jkt_tensor_live_allocation_count = 0;
static uint64_t jkt_tensor_total_allocated_bytes = 0;
static uint64_t jkt_tensor_total_freed_bytes = 0;
static uint64_t jkt_tensor_current_live_bytes = 0;
static uint64_t jkt_tensor_retain_calls = 0;
static uint64_t jkt_tensor_release_calls = 0;
static uint64_t jkt_tensor_copy_calls = 0;
static uint64_t jkt_tensor_assign_calls = 0;
static uint64_t jkt_object_total_allocations = 0;
static uint64_t jkt_object_total_frees = 0;
static uint64_t jkt_object_live_allocation_count = 0;
static uint64_t jkt_object_total_allocated_bytes = 0;
static uint64_t jkt_object_total_freed_bytes = 0;
static uint64_t jkt_object_current_live_bytes = 0;
static uint64_t jkt_object_retain_calls = 0;
static uint64_t jkt_object_release_calls = 0;
static uint64_t jkt_model_save_calls = 0;
static uint64_t jkt_model_file_loads = 0;
static uint64_t jkt_model_cache_hits = 0;
static jkt_arena jkt_default_arena = {0};
static jmp_buf *jkt_try_stack[64] = {0};
static uint32_t jkt_try_depth = 0;
static char jkt_try_error_message[512] = {0};

void jkt_print_i64(int64_t value);
void jkt_print_u64(uint64_t value);
void jkt_print_f64(double value);
void jkt_tensor_release(jkt_tensor_desc *tensor);
static void jkt_tensor_require_data(const jkt_tensor_desc *tensor, const char *context);

static void jkt_flush_stdout(void) {
    fflush(stdout);
}

void jkt_runtime_error(const char *message) {
    if (jkt_try_depth > 0) {
        snprintf(jkt_try_error_message, sizeof(jkt_try_error_message), "%s",
                 message == NULL ? "runtime error" : message);
        longjmp(*jkt_try_stack[jkt_try_depth - 1], 1);
    }
    fprintf(stderr, "%s\n", message);
    exit(1);
}

void *jkt_try_buffer_alloc(void) {
    jmp_buf *buffer = (jmp_buf *)calloc(1, sizeof(jmp_buf));
    if (buffer == NULL) {
        jkt_runtime_error("runtime error: allocation try/catch impossible");
    }
    return buffer;
}

void jkt_try_buffer_free(void *buffer) {
    free(buffer);
}

void jkt_try_push(void *buffer) {
    if (buffer == NULL || jkt_try_depth >= 64) {
        jkt_runtime_error("runtime error: profondeur try/catch invalide");
    }
    jkt_try_stack[jkt_try_depth++] = (jmp_buf *)buffer;
}

void jkt_try_pop(void) {
    if (jkt_try_depth > 0) {
        jkt_try_stack[--jkt_try_depth] = NULL;
    }
}

const char *jkt_try_error(void) {
    return jkt_try_error_message;
}

const char *jkt_runtime_version(void) {
    return "jkatems_runtime/0.1.0";
}

void jkt_runtime_diagnostics(void) {
    puts("jkatems_runtime/0.1.0");
    puts("features: tensor_alloc tensor_refcount tensor_assign tensor_arena tensor_print object_heap object_refcount object_destructor model_jkm model_cache matmul relu softmax sparse_coo sparse_csr sparse_convert read print");
    printf("tensor_memory: live_allocations=%llu live_bytes=%llu total_allocations=%llu total_frees=%llu total_allocated_bytes=%llu total_freed_bytes=%llu retains=%llu releases=%llu copies=%llu assigns=%llu\n",
           (unsigned long long)jkt_tensor_live_allocation_count,
           (unsigned long long)jkt_tensor_current_live_bytes,
           (unsigned long long)jkt_tensor_total_allocations,
           (unsigned long long)jkt_tensor_total_frees,
           (unsigned long long)jkt_tensor_total_allocated_bytes,
           (unsigned long long)jkt_tensor_total_freed_bytes,
           (unsigned long long)jkt_tensor_retain_calls,
           (unsigned long long)jkt_tensor_release_calls,
           (unsigned long long)jkt_tensor_copy_calls,
           (unsigned long long)jkt_tensor_assign_calls);
    printf("object_memory: live_allocations=%llu live_bytes=%llu total_allocations=%llu total_frees=%llu total_allocated_bytes=%llu total_freed_bytes=%llu retains=%llu releases=%llu\n",
           (unsigned long long)jkt_object_live_allocation_count,
           (unsigned long long)jkt_object_current_live_bytes,
           (unsigned long long)jkt_object_total_allocations,
           (unsigned long long)jkt_object_total_frees,
           (unsigned long long)jkt_object_total_allocated_bytes,
           (unsigned long long)jkt_object_total_freed_bytes,
           (unsigned long long)jkt_object_retain_calls,
           (unsigned long long)jkt_object_release_calls);
    printf("tensor_arena: cached_blocks=%llu cached_bytes=%llu system_allocations=%llu system_frees=%llu reuses=%llu\n",
           (unsigned long long)jkt_default_arena.cached_blocks,
           (unsigned long long)jkt_default_arena.cached_bytes,
           (unsigned long long)jkt_default_arena.system_allocations,
           (unsigned long long)jkt_default_arena.system_frees,
           (unsigned long long)jkt_default_arena.reuse_count);
    printf("model_persistence: saves=%llu file_loads=%llu cache_hits=%llu\n",
           (unsigned long long)jkt_model_save_calls,
           (unsigned long long)jkt_model_file_loads,
           (unsigned long long)jkt_model_cache_hits);
}

int64_t jkt_profile_begin(void) {
    return (int64_t)clock();
}

void jkt_profile_end(int64_t started) {
    double milliseconds =
        ((double)((int64_t)clock() - started) * 1000.0) / (double)CLOCKS_PER_SEC;
    printf("profile: %.3f ms\n", milliseconds);
    jkt_flush_stdout();
}

static void jkt_tensor_note_alloc(uint64_t byte_size) {
    jkt_tensor_total_allocations++;
    jkt_tensor_live_allocation_count++;
    jkt_tensor_total_allocated_bytes += byte_size;
    jkt_tensor_current_live_bytes += byte_size;
}

static void jkt_tensor_note_free(uint64_t byte_size) {
    jkt_tensor_total_frees++;
    if (jkt_tensor_live_allocation_count > 0) {
        jkt_tensor_live_allocation_count--;
    }
    jkt_tensor_total_freed_bytes += byte_size;
    if (jkt_tensor_current_live_bytes >= byte_size) {
        jkt_tensor_current_live_bytes -= byte_size;
    } else {
        jkt_tensor_current_live_bytes = 0;
    }
}

static void jkt_object_note_alloc(uint64_t byte_size) {
    jkt_object_total_allocations++;
    jkt_object_live_allocation_count++;
    jkt_object_total_allocated_bytes += byte_size;
    jkt_object_current_live_bytes += byte_size;
}

static void jkt_object_note_free(uint64_t byte_size) {
    jkt_object_total_frees++;
    if (jkt_object_live_allocation_count > 0) {
        jkt_object_live_allocation_count--;
    }
    jkt_object_total_freed_bytes += byte_size;
    if (jkt_object_current_live_bytes >= byte_size) {
        jkt_object_current_live_bytes -= byte_size;
    } else {
        jkt_object_current_live_bytes = 0;
    }
}

void *jkt_object_alloc(int64_t requested_byte_size,
                       const char *type_name,
                       jkt_object_destructor destructor) {
    if (requested_byte_size < 0) {
        jkt_runtime_error("runtime error: taille allocation objet invalide");
    }

    uint64_t byte_size = (uint64_t)requested_byte_size;
    uint64_t payload_size = byte_size == 0 ? 1 : byte_size;
    uint64_t total_size = payload_size + sizeof(jkt_object_allocation_header);
    if (total_size < payload_size) {
        jkt_runtime_error("runtime error: taille allocation objet invalide");
    }

    jkt_object_allocation_header *header =
        (jkt_object_allocation_header *)calloc(1, (size_t)total_size);
    if (header == NULL) {
        jkt_runtime_error("runtime error: allocation objet impossible");
    }

    header->magic = JKT_OBJECT_ALLOCATION_MAGIC;
    header->ref_count = 1;
    header->byte_size = payload_size;
    header->type_name = type_name;
    header->destructor = destructor;
    jkt_object_note_alloc(payload_size);

    return (void *)(header + 1);
}

static jkt_object_allocation_header *jkt_object_header_from_data(void *ptr) {
    if (ptr == NULL) {
        return NULL;
    }

    jkt_object_allocation_header *header = ((jkt_object_allocation_header *)ptr) - 1;
    if (header->magic != JKT_OBJECT_ALLOCATION_MAGIC) {
        jkt_runtime_error("runtime error: pointeur objet invalide");
    }
    return header;
}

void jkt_object_retain(void *ptr) {
    jkt_object_allocation_header *header = jkt_object_header_from_data(ptr);
    if (header == NULL) {
        jkt_runtime_error("runtime error: retain objet null");
    }
    if (header->ref_count == UINT64_MAX) {
        jkt_runtime_error("runtime error: compteur de references objet sature");
    }
    header->ref_count++;
    jkt_object_retain_calls++;
}

void jkt_object_release(void *ptr) {
    jkt_object_allocation_header *header = jkt_object_header_from_data(ptr);
    if (header == NULL) {
        return;
    }
    if (header->ref_count == 0) {
        jkt_runtime_error("runtime error: double liberation objet");
    }

    header->ref_count--;
    jkt_object_release_calls++;
    if (header->ref_count != 0) {
        return;
    }

    if (header->destructor != NULL) {
        header->destructor((void *)(header + 1));
    }

    uint64_t byte_size = header->byte_size;
    header->magic = 0;
    jkt_object_note_free(byte_size);
    free(header);
}

uint64_t jkt_object_ref_count(void *ptr) {
    jkt_object_allocation_header *header = jkt_object_header_from_data(ptr);
    if (header == NULL) {
        return 0;
    }
    return header->ref_count;
}

uint64_t jkt_object_live_allocations(void) {
    return jkt_object_live_allocation_count;
}

uint64_t jkt_object_live_bytes(void) {
    return jkt_object_current_live_bytes;
}

jkt_tensor_desc *jkt_tensor_desc_alloc(void) {
    jkt_tensor_desc *desc = (jkt_tensor_desc *)calloc(1, sizeof(jkt_tensor_desc));
    if (desc == NULL) {
        jkt_runtime_error("runtime error: allocation descripteur Tensor impossible");
    }
    return desc;
}

int64_t *jkt_tensor_i64_array_alloc(int64_t count) {
    if (count <= 0) {
        return NULL;
    }
    uint64_t byte_size = (uint64_t)count * sizeof(int64_t);
    if (byte_size / sizeof(int64_t) != (uint64_t)count) {
        jkt_runtime_error("runtime error: taille metadata Tensor invalide");
    }
    int64_t *values = (int64_t *)calloc((size_t)count, sizeof(int64_t));
    if (values == NULL) {
        jkt_runtime_error("runtime error: allocation metadata Tensor impossible");
    }
    return values;
}

void jkt_tensor_desc_free(jkt_tensor_desc *desc) {
    if (desc == NULL) {
        return;
    }
    jkt_tensor_release(desc);
    free((void *)desc->shape);
    free((void *)desc->strides);
    desc->shape = NULL;
    desc->strides = NULL;
    free(desc);
}

void *jkt_arena_create(void) {
    jkt_arena *arena = (jkt_arena *)calloc(1, sizeof(jkt_arena));
    if (arena == NULL) {
        jkt_runtime_error("runtime error: allocation arena CPU impossible");
    }
    return arena;
}

static void jkt_arena_free_cached_blocks(jkt_arena *arena) {
    jkt_tensor_allocation_header *header = arena->free_list;
    while (header != NULL) {
        jkt_tensor_allocation_header *next = header->next;
        header->magic = 0;
        free(header);
        arena->system_frees++;
        header = next;
    }
    arena->free_list = NULL;
    arena->cached_blocks = 0;
    arena->cached_bytes = 0;
}

void jkt_arena_reset(void *arena_ptr) {
    jkt_arena *arena = arena_ptr == NULL ? &jkt_default_arena : (jkt_arena *)arena_ptr;
    jkt_arena_free_cached_blocks(arena);
}

void jkt_arena_destroy(void *arena_ptr) {
    if (arena_ptr == NULL) {
        jkt_arena_reset(NULL);
        return;
    }
    jkt_arena *arena = (jkt_arena *)arena_ptr;
    jkt_arena_free_cached_blocks(arena);
    free(arena);
}

static jkt_arena *jkt_arena_or_default(void *arena_ptr) {
    return arena_ptr == NULL ? &jkt_default_arena : (jkt_arena *)arena_ptr;
}

static jkt_tensor_allocation_header *jkt_arena_take_block(jkt_arena *arena,
                                                          uint64_t byte_size) {
    jkt_tensor_allocation_header **cursor = &arena->free_list;
    while (*cursor != NULL) {
        jkt_tensor_allocation_header *header = *cursor;
        if (header->byte_size == byte_size) {
            *cursor = header->next;
            header->next = NULL;
            arena->cached_blocks--;
            arena->cached_bytes -= byte_size;
            arena->reuse_count++;
            return header;
        }
        cursor = &header->next;
    }
    return NULL;
}

static void jkt_arena_cache_block(jkt_tensor_allocation_header *header) {
    jkt_arena *arena = header->arena == NULL ? &jkt_default_arena : header->arena;
    header->ref_count = 0;
    header->next = arena->free_list;
    arena->free_list = header;
    arena->cached_blocks++;
    arena->cached_bytes += header->byte_size;
}

void *jkt_tensor_alloc_in_arena(void *arena_ptr, int64_t requested_byte_size) {
    if (requested_byte_size <= 0) {
        jkt_runtime_error("runtime error: taille allocation Tensor invalide");
    }
    uint64_t byte_size = (uint64_t)requested_byte_size;
    jkt_arena *arena = jkt_arena_or_default(arena_ptr);
    jkt_tensor_allocation_header *reused = jkt_arena_take_block(arena, byte_size);
    if (reused != NULL) {
        reused->magic = JKT_TENSOR_ALLOCATION_MAGIC;
        reused->ref_count = 1;
        reused->arena = arena;
        jkt_tensor_note_alloc(byte_size);
        return (void *)(reused + 1);
    }

    uint64_t total_size = byte_size + sizeof(jkt_tensor_allocation_header);
    if (total_size < byte_size) {
        jkt_runtime_error("runtime error: taille allocation Tensor invalide");
    }

    jkt_tensor_allocation_header *header =
        (jkt_tensor_allocation_header *)malloc((size_t)total_size);
    if (header == NULL) {
        jkt_runtime_error("runtime error: allocation Tensor impossible");
    }
    header->magic = JKT_TENSOR_ALLOCATION_MAGIC;
    header->ref_count = 1;
    header->byte_size = byte_size;
    header->next = NULL;
    header->arena = arena;
    arena->system_allocations++;
    jkt_tensor_note_alloc(byte_size);

    return (void *)(header + 1);
}

void *jkt_tensor_alloc(int64_t byte_size) {
    return jkt_tensor_alloc_in_arena(NULL, byte_size);
}

static jkt_tensor_allocation_header *jkt_tensor_allocation_header_from_data(void *ptr) {
    if (ptr == NULL) {
        return NULL;
    }

    jkt_tensor_allocation_header *header = ((jkt_tensor_allocation_header *)ptr) - 1;
    if (header->magic != JKT_TENSOR_ALLOCATION_MAGIC) {
        jkt_runtime_error("runtime error: pointeur Tensor invalide");
    }
    return header;
}

void jkt_tensor_free(void *ptr) {
    jkt_tensor_allocation_header *header = jkt_tensor_allocation_header_from_data(ptr);
    if (header == NULL) {
        return;
    }
    uint64_t byte_size = header->byte_size;
    jkt_arena *arena = header->arena == NULL ? &jkt_default_arena : header->arena;
    header->magic = 0;
    jkt_tensor_note_free(byte_size);
    arena->system_frees++;
    free(header);
}

void jkt_tensor_retain(jkt_tensor_desc *tensor) {
    if (tensor == NULL || tensor->data == NULL) {
        jkt_runtime_error("runtime error: retain Tensor null");
    }

    jkt_tensor_allocation_header *header =
        jkt_tensor_allocation_header_from_data(tensor->data);
    if (header->ref_count == UINT64_MAX) {
        jkt_runtime_error("runtime error: compteur de references Tensor sature");
    }
    header->ref_count++;
    jkt_tensor_retain_calls++;
}

void jkt_tensor_release(jkt_tensor_desc *tensor) {
    if (tensor == NULL || tensor->data == NULL) {
        if (tensor != NULL && tensor->storage == JKT_STORAGE_SPARSE) {
            free(tensor->indices);
            free(tensor->indptr);
            tensor->indices = NULL;
            tensor->indptr = NULL;
            tensor->nnz = 0;
        }
        return;
    }

    jkt_tensor_allocation_header *header =
        jkt_tensor_allocation_header_from_data(tensor->data);
    if (header->ref_count == 0) {
        jkt_runtime_error("runtime error: double liberation Tensor");
    }
    header->ref_count--;
    jkt_tensor_release_calls++;
    if (header->ref_count == 0) {
        uint64_t byte_size = header->byte_size;
        jkt_tensor_note_free(byte_size);
        jkt_arena_cache_block(header);
    }
    tensor->data = NULL;
    if (tensor->storage == JKT_STORAGE_SPARSE) {
        free(tensor->indices);
        free(tensor->indptr);
        tensor->indices = NULL;
        tensor->indptr = NULL;
        tensor->nnz = 0;
    }
}

uint64_t jkt_tensor_ref_count(const jkt_tensor_desc *tensor) {
    if (tensor == NULL || tensor->data == NULL) {
        return 0;
    }

    jkt_tensor_allocation_header *header =
        jkt_tensor_allocation_header_from_data(tensor->data);
    return header->ref_count;
}

uint64_t jkt_tensor_live_allocations(void) {
    return jkt_tensor_live_allocation_count;
}

uint64_t jkt_tensor_live_bytes(void) {
    return jkt_tensor_current_live_bytes;
}

uint64_t jkt_tensor_total_allocation_count(void) {
    return jkt_tensor_total_allocations;
}

uint64_t jkt_tensor_total_free_count(void) {
    return jkt_tensor_total_frees;
}

void jkt_tensor_require_element_count(const jkt_tensor_desc *tensor,
                                      int64_t expected_count) {
    if (tensor == NULL) {
        jkt_runtime_error("runtime error: Tensor null");
    }
    if (tensor->element_count != expected_count) {
        jkt_runtime_error("runtime error: nombre d'elements Tensor incompatible avec shape");
    }
}

int64_t jkt_tensor_require_positive_dimension(int64_t dimension) {
    if (dimension <= 0) {
        jkt_runtime_error("runtime error: dimension Tensor invalide");
    }
    return dimension;
}

static const char *jkt_dtype_name(int32_t dtype) {
    switch (dtype) {
    case JKT_DTYPE_I8:
        return "Int8";
    case JKT_DTYPE_I16:
        return "Int16";
    case JKT_DTYPE_I32:
        return "Int32";
    case JKT_DTYPE_I64:
        return "Int64";
    case JKT_DTYPE_U8:
        return "UInt8";
    case JKT_DTYPE_U16:
        return "UInt16";
    case JKT_DTYPE_U32:
        return "UInt32";
    case JKT_DTYPE_U64:
        return "UInt64";
    case JKT_DTYPE_F32:
        return "Float32";
    case JKT_DTYPE_F64:
        return "Float64";
    case JKT_DTYPE_I4:
        return "Int4";
    case JKT_DTYPE_F4:
        return "Float4";
    case JKT_DTYPE_F8:
        return "Float8";
    case JKT_DTYPE_F16:
        return "Float16";
    default:
        return "Unknown";
    }
}

static uint64_t jkt_dtype_size(int32_t dtype) {
    switch (dtype) {
    case JKT_DTYPE_I8:
    case JKT_DTYPE_I4:
    case JKT_DTYPE_U8:
        return 1;
    case JKT_DTYPE_I16:
    case JKT_DTYPE_U16:
        return 2;
    case JKT_DTYPE_I32:
    case JKT_DTYPE_U32:
    case JKT_DTYPE_F32:
    case JKT_DTYPE_F4:
    case JKT_DTYPE_F8:
    case JKT_DTYPE_F16:
        return 4;
    case JKT_DTYPE_I64:
    case JKT_DTYPE_U64:
    case JKT_DTYPE_F64:
        return 8;
    default:
        jkt_runtime_error("runtime error: dtype Tensor inconnu");
    }
    return 0;
}

static int jkt_tensor_value_is_zero(const jkt_tensor_desc *tensor, int64_t index) {
    switch (tensor->dtype) {
    case JKT_DTYPE_I4:
    case JKT_DTYPE_I8:
        return ((int8_t *)tensor->data)[index] == 0;
    case JKT_DTYPE_I16:
        return ((int16_t *)tensor->data)[index] == 0;
    case JKT_DTYPE_I32:
        return ((int32_t *)tensor->data)[index] == 0;
    case JKT_DTYPE_I64:
        return ((int64_t *)tensor->data)[index] == 0;
    case JKT_DTYPE_U8:
        return ((uint8_t *)tensor->data)[index] == 0;
    case JKT_DTYPE_U16:
        return ((uint16_t *)tensor->data)[index] == 0;
    case JKT_DTYPE_U32:
        return ((uint32_t *)tensor->data)[index] == 0;
    case JKT_DTYPE_U64:
        return ((uint64_t *)tensor->data)[index] == 0;
    case JKT_DTYPE_F4:
    case JKT_DTYPE_F8:
    case JKT_DTYPE_F16:
    case JKT_DTYPE_F32:
        return ((float *)tensor->data)[index] == 0.0f;
    case JKT_DTYPE_F64:
        return ((double *)tensor->data)[index] == 0.0;
    default:
        jkt_runtime_error("runtime error: dtype Tensor inconnu");
    }
    return 1;
}

static void jkt_tensor_copy_element(void *dest, int64_t dest_index,
                                    const jkt_tensor_desc *source,
                                    int64_t source_index) {
    uint64_t byte_size = jkt_dtype_size(source->dtype);
    memcpy((uint8_t *)dest + (uint64_t)dest_index * byte_size,
           (uint8_t *)source->data + (uint64_t)source_index * byte_size,
           (size_t)byte_size);
}

static int jkt_tensor_is_sparse_real(const jkt_tensor_desc *tensor) {
    return tensor != NULL && tensor->storage == JKT_STORAGE_SPARSE;
}

static int jkt_tensor_is_sparse_debug(const jkt_tensor_desc *tensor) {
    return tensor != NULL && tensor->storage == JKT_STORAGE_SPARSE_DEBUG;
}

static int jkt_tensor_is_dense_backed(const jkt_tensor_desc *tensor) {
    return tensor != NULL &&
           (tensor->storage == JKT_STORAGE_DENSE ||
            tensor->storage == JKT_STORAGE_SPARSE_DEBUG);
}

static int64_t jkt_sparse_flat_index_2d(const jkt_tensor_desc *tensor,
                                        int64_t nnz_index) {
    if (tensor->pattern != NULL && strcmp(tensor->pattern, "csr") == 0) {
        int64_t rows = tensor->shape[0];
        int64_t row = 0;
        while (row + 1 < rows && tensor->indptr[row + 1] <= nnz_index) {
            row++;
        }
        return row * tensor->shape[1] + tensor->indices[nnz_index];
    }
    return tensor->indices[nnz_index * 2] * tensor->shape[1] +
           tensor->indices[nnz_index * 2 + 1];
}

void jkt_sparse_finalize(jkt_tensor_desc *tensor) {
    if (tensor == NULL || tensor->storage != JKT_STORAGE_SPARSE) {
        return;
    }
    jkt_tensor_require_data(tensor, "sparse_tensor");
    if (tensor->rank != 2) {
        jkt_runtime_error("runtime error: SparseTensor V1 exige rank 2");
    }
    if (tensor->pattern == NULL ||
        (strcmp(tensor->pattern, "coo") != 0 && strcmp(tensor->pattern, "csr") != 0)) {
        jkt_runtime_error("runtime error: SparseTensor V1 exige pattern coo ou csr");
    }

    int64_t nnz = 0;
    for (int64_t i = 0; i < tensor->element_count; i++) {
        if (!jkt_tensor_value_is_zero(tensor, i)) {
            nnz++;
        }
    }

    void *dense_data = tensor->data;
    uint64_t value_size = jkt_dtype_size(tensor->dtype);
    void *values = nnz > 0 ? jkt_tensor_alloc((int64_t)((uint64_t)nnz * value_size)) : NULL;
    int64_t *indices = NULL;
    int64_t *indptr = NULL;
    if (strcmp(tensor->pattern, "csr") == 0) {
        indices = nnz > 0 ? (int64_t *)calloc((size_t)nnz, sizeof(int64_t)) : NULL;
        indptr = (int64_t *)calloc((size_t)(tensor->shape[0] + 1), sizeof(int64_t));
    } else {
        indices = nnz > 0 ? (int64_t *)calloc((size_t)(nnz * 2), sizeof(int64_t)) : NULL;
    }
    if ((nnz > 0 && (values == NULL || indices == NULL)) ||
        (strcmp(tensor->pattern, "csr") == 0 && indptr == NULL)) {
        jkt_runtime_error("runtime error: allocation SparseTensor impossible");
    }

    int64_t cursor = 0;
    for (int64_t row = 0; row < tensor->shape[0]; row++) {
        if (indptr != NULL) {
            indptr[row] = cursor;
        }
        for (int64_t col = 0; col < tensor->shape[1]; col++) {
            int64_t flat = row * tensor->shape[1] + col;
            if (jkt_tensor_value_is_zero(tensor, flat)) {
                continue;
            }
            jkt_tensor_copy_element(values, cursor, tensor, flat);
            if (indptr != NULL) {
                indices[cursor] = col;
            } else {
                indices[cursor * 2] = row;
                indices[cursor * 2 + 1] = col;
            }
            cursor++;
        }
    }
    if (indptr != NULL) {
        indptr[tensor->shape[0]] = cursor;
    }

    jkt_tensor_free(dense_data);
    tensor->data = values;
    tensor->indices = indices;
    tensor->indptr = indptr;
    tensor->nnz = nnz;
}

static void jkt_tensor_require_compatible(const jkt_tensor_desc *dest,
                                          const jkt_tensor_desc *source) {
    if (dest->dtype != source->dtype) {
        jkt_runtime_error("runtime error: copie Tensor dtype incompatible");
    }
    if (dest->storage != source->storage) {
        jkt_runtime_error("runtime error: copie Tensor storage incompatible");
    }
    if (dest->storage == JKT_STORAGE_SPARSE) {
        const char *dest_pattern = dest->pattern == NULL ? "" : dest->pattern;
        const char *source_pattern = source->pattern == NULL ? "" : source->pattern;
        if (strcmp(dest_pattern, source_pattern) != 0) {
            jkt_runtime_error("runtime error: copie SparseTensor pattern incompatible");
        }
    }
    if (dest->rank != source->rank) {
        jkt_runtime_error("runtime error: copie Tensor rank incompatible");
    }
    if (dest->element_count != source->element_count) {
        jkt_runtime_error("runtime error: copie Tensor taille incompatible");
    }
    for (int64_t i = 0; i < dest->rank; i++) {
        if (dest->shape[i] != source->shape[i]) {
            jkt_runtime_error("runtime error: copie Tensor shape incompatible");
        }
    }
}

static void jkt_tensor_require_data(const jkt_tensor_desc *tensor, const char *context) {
    if (tensor == NULL || tensor->shape == NULL || tensor->strides == NULL ||
        (tensor->data == NULL &&
         !(tensor->storage == JKT_STORAGE_SPARSE && tensor->nnz == 0))) {
        fprintf(stderr, "runtime error: Tensor invalide dans %s\n", context);
        exit(1);
    }
}

static void jkt_tensor_zero_dense_payload(jkt_tensor_desc *tensor) {
    uint64_t byte_size =
        (uint64_t)tensor->element_count * jkt_dtype_size(tensor->dtype);
    memset(tensor->data, 0, (size_t)byte_size);
}

static void jkt_tensor_copy_dense_payload_from_any(jkt_tensor_desc *dest,
                                                   const jkt_tensor_desc *source) {
    jkt_tensor_require_data(dest, "conversion Tensor");
    jkt_tensor_require_data(source, "conversion Tensor");
    if (dest->dtype != source->dtype || dest->rank != source->rank ||
        dest->element_count != source->element_count) {
        jkt_runtime_error("runtime error: conversion Tensor incompatible");
    }
    for (int64_t i = 0; i < dest->rank; i++) {
        if (dest->shape[i] != source->shape[i]) {
            jkt_runtime_error("runtime error: conversion Tensor shape incompatible");
        }
    }

    if (jkt_tensor_is_dense_backed(source)) {
        uint64_t byte_size =
            (uint64_t)source->element_count * jkt_dtype_size(source->dtype);
        memcpy(dest->data, source->data, (size_t)byte_size);
        return;
    }

    jkt_tensor_zero_dense_payload(dest);
    for (int64_t nz = 0; nz < source->nnz; nz++) {
        int64_t flat = jkt_sparse_flat_index_2d(source, nz);
        jkt_tensor_copy_element(dest->data, flat, source, nz);
    }
}

void jkt_tensor_to_sparse_coo(jkt_tensor_desc *dest, const jkt_tensor_desc *source) {
    if (dest == NULL) {
        jkt_runtime_error("runtime error: conversion COO destination null");
    }
    dest->storage = JKT_STORAGE_SPARSE;
    dest->pattern = "coo";
    jkt_tensor_copy_dense_payload_from_any(dest, source);
    jkt_sparse_finalize(dest);
}

void jkt_tensor_to_sparse_csr(jkt_tensor_desc *dest, const jkt_tensor_desc *source) {
    if (dest == NULL) {
        jkt_runtime_error("runtime error: conversion CSR destination null");
    }
    dest->storage = JKT_STORAGE_SPARSE;
    dest->pattern = "csr";
    jkt_tensor_copy_dense_payload_from_any(dest, source);
    jkt_sparse_finalize(dest);
}

void jkt_sparse_to_dense(jkt_tensor_desc *dest, const jkt_tensor_desc *source) {
    if (dest == NULL) {
        jkt_runtime_error("runtime error: conversion dense destination null");
    }
    dest->storage = JKT_STORAGE_DENSE;
    dest->pattern = NULL;
    jkt_tensor_copy_dense_payload_from_any(dest, source);
}

static double jkt_tensor_get_numeric(const jkt_tensor_desc *tensor, int64_t index) {
    switch (tensor->dtype) {
    case JKT_DTYPE_I4:
    case JKT_DTYPE_I8: return ((int8_t *)tensor->data)[index];
    case JKT_DTYPE_I16: return ((int16_t *)tensor->data)[index];
    case JKT_DTYPE_I32: return ((int32_t *)tensor->data)[index];
    case JKT_DTYPE_I64: return (double)((int64_t *)tensor->data)[index];
    case JKT_DTYPE_U8: return ((uint8_t *)tensor->data)[index];
    case JKT_DTYPE_U16: return ((uint16_t *)tensor->data)[index];
    case JKT_DTYPE_U32: return ((uint32_t *)tensor->data)[index];
    case JKT_DTYPE_U64: return (double)((uint64_t *)tensor->data)[index];
    case JKT_DTYPE_F4:
    case JKT_DTYPE_F8:
    case JKT_DTYPE_F16:
    case JKT_DTYPE_F32: return ((float *)tensor->data)[index];
    case JKT_DTYPE_F64: return ((double *)tensor->data)[index];
    default: jkt_runtime_error("runtime error: dtype source de cast inconnu");
    }
    return 0.0;
}

static void jkt_tensor_set_numeric(jkt_tensor_desc *tensor, int64_t index, double value) {
    switch (tensor->dtype) {
    case JKT_DTYPE_I4:
        if (value < -8.0) value = -8.0;
        if (value > 7.0) value = 7.0;
        ((int8_t *)tensor->data)[index] = (int8_t)value;
        break;
    case JKT_DTYPE_I8: ((int8_t *)tensor->data)[index] = (int8_t)value; break;
    case JKT_DTYPE_I16: ((int16_t *)tensor->data)[index] = (int16_t)value; break;
    case JKT_DTYPE_I32: ((int32_t *)tensor->data)[index] = (int32_t)value; break;
    case JKT_DTYPE_I64: ((int64_t *)tensor->data)[index] = (int64_t)value; break;
    case JKT_DTYPE_U8: ((uint8_t *)tensor->data)[index] = (uint8_t)value; break;
    case JKT_DTYPE_U16: ((uint16_t *)tensor->data)[index] = (uint16_t)value; break;
    case JKT_DTYPE_U32: ((uint32_t *)tensor->data)[index] = (uint32_t)value; break;
    case JKT_DTYPE_U64: ((uint64_t *)tensor->data)[index] = (uint64_t)value; break;
    case JKT_DTYPE_F4:
    case JKT_DTYPE_F8:
    case JKT_DTYPE_F16:
    case JKT_DTYPE_F32: ((float *)tensor->data)[index] = (float)value; break;
    case JKT_DTYPE_F64: ((double *)tensor->data)[index] = value; break;
    default: jkt_runtime_error("runtime error: dtype cible de cast inconnu");
    }
}

void jkt_tensor_cast(jkt_tensor_desc *dest, const jkt_tensor_desc *source) {
    jkt_tensor_require_data(dest, "cast Tensor destination");
    jkt_tensor_require_data(source, "cast Tensor source");
    if (!jkt_tensor_is_dense_backed(dest) || !jkt_tensor_is_dense_backed(source)) {
        jkt_runtime_error("runtime error: quantize/dequantize sparse non supporte");
    }
    if (dest->rank != source->rank || dest->element_count != source->element_count) {
        jkt_runtime_error("runtime error: shape incompatible dans cast Tensor");
    }
    for (int64_t dimension = 0; dimension < dest->rank; dimension++) {
        if (dest->shape[dimension] != source->shape[dimension]) {
            jkt_runtime_error("runtime error: shape incompatible dans cast Tensor");
        }
    }
    for (int64_t index = 0; index < dest->element_count; index++) {
        jkt_tensor_set_numeric(dest, index, jkt_tensor_get_numeric(source, index));
    }
}

static void jkt_tensor_require_same_shape(const jkt_tensor_desc *dest,
                                          const jkt_tensor_desc *source,
                                          const char *context) {
    if (dest->rank != source->rank || dest->element_count != source->element_count) {
        fprintf(stderr, "runtime error: shape Tensor incompatible dans %s\n", context);
        exit(1);
    }
    for (int64_t i = 0; i < dest->rank; i++) {
        if (dest->shape[i] != source->shape[i]) {
            fprintf(stderr, "runtime error: shape Tensor incompatible dans %s\n", context);
            exit(1);
        }
    }
}

void jkt_tensor_copy(jkt_tensor_desc *dest, const jkt_tensor_desc *source) {
    if (dest == NULL || source == NULL) {
        jkt_runtime_error("runtime error: copie Tensor null");
    }
    if (dest->data == NULL ||
        (source->data == NULL && !(source->storage == JKT_STORAGE_SPARSE && source->nnz == 0))) {
        jkt_runtime_error("runtime error: copie Tensor data null");
    }

    jkt_tensor_require_compatible(dest, source);

    if (source->storage == JKT_STORAGE_SPARSE) {
        jkt_tensor_free(dest->data);
        free(dest->indices);
        free(dest->indptr);
        dest->data = NULL;
        dest->indices = NULL;
        dest->indptr = NULL;
        dest->nnz = source->nnz;
        if (source->nnz > 0) {
            uint64_t byte_size = (uint64_t)source->nnz * jkt_dtype_size(source->dtype);
            dest->data = jkt_tensor_alloc((int64_t)byte_size);
            memcpy(dest->data, source->data, (size_t)byte_size);
            int64_t index_count =
                source->pattern != NULL && strcmp(source->pattern, "csr") == 0
                    ? source->nnz
                    : source->nnz * 2;
            dest->indices = (int64_t *)calloc((size_t)index_count, sizeof(int64_t));
            if (dest->indices == NULL) {
                jkt_runtime_error("runtime error: copie SparseTensor indices impossible");
            }
            memcpy(dest->indices, source->indices,
                   (size_t)index_count * sizeof(int64_t));
        }
        if (source->pattern != NULL && strcmp(source->pattern, "csr") == 0) {
            int64_t indptr_count = source->shape[0] + 1;
            dest->indptr = (int64_t *)calloc((size_t)indptr_count, sizeof(int64_t));
            if (dest->indptr == NULL) {
                jkt_runtime_error("runtime error: copie SparseTensor indptr impossible");
            }
            memcpy(dest->indptr, source->indptr,
                   (size_t)indptr_count * sizeof(int64_t));
        }
        jkt_tensor_copy_calls++;
        return;
    }

    uint64_t byte_size = (uint64_t)source->element_count * jkt_dtype_size(source->dtype);
    memcpy(dest->data, source->data, (size_t)byte_size);
    jkt_tensor_copy_calls++;
}

typedef struct jkt_cached_tensor {
    char *path;
    char *model_type;
    char *field_name;
    jkt_tensor_desc tensor;
    struct jkt_cached_tensor *next;
} jkt_cached_tensor;

typedef struct jkt_loaded_model_file {
    char *path;
    struct jkt_loaded_model_file *next;
} jkt_loaded_model_file;

static jkt_cached_tensor *jkt_model_cache = NULL;
static jkt_loaded_model_file *jkt_loaded_model_files = NULL;

static char *jkt_string_clone(const char *value) {
    if (value == NULL) {
        value = "";
    }
    size_t len = strlen(value);
    char *copy = (char *)malloc(len + 1);
    if (copy == NULL) {
        jkt_runtime_error("runtime error: allocation chaine modele impossible");
    }
    memcpy(copy, value, len + 1);
    return copy;
}

static uint64_t jkt_tensor_payload_element_count(const jkt_tensor_desc *tensor) {
    if (tensor->storage == JKT_STORAGE_SPARSE) {
        return tensor->nnz < 0 ? 0 : (uint64_t)tensor->nnz;
    }
    return tensor->element_count < 0 ? 0 : (uint64_t)tensor->element_count;
}

static uint64_t jkt_tensor_payload_byte_size(const jkt_tensor_desc *tensor) {
    return jkt_tensor_payload_element_count(tensor) * jkt_dtype_size(tensor->dtype);
}

static int64_t jkt_sparse_index_count(const jkt_tensor_desc *tensor) {
    if (tensor->storage != JKT_STORAGE_SPARSE || tensor->nnz <= 0) {
        return 0;
    }
    if (tensor->pattern != NULL && strcmp(tensor->pattern, "csr") == 0) {
        return tensor->nnz;
    }
    return tensor->nnz * 2;
}

static int64_t jkt_sparse_indptr_count(const jkt_tensor_desc *tensor) {
    if (tensor->storage != JKT_STORAGE_SPARSE || tensor->pattern == NULL ||
        strcmp(tensor->pattern, "csr") != 0) {
        return 0;
    }
    if (tensor->rank < 1 || tensor->shape == NULL) {
        jkt_runtime_error("runtime error: SparseTensor CSR invalide");
    }
    return tensor->shape[0] + 1;
}

static void jkt_write_bytes(FILE *file, const void *data, uint64_t byte_size,
                            const char *context) {
    if (byte_size == 0) {
        return;
    }
    if (data == NULL) {
        jkt_runtime_error(context);
    }
    if (fwrite(data, 1, (size_t)byte_size, file) != (size_t)byte_size) {
        jkt_runtime_error("runtime error: ecriture fichier .jkm impossible");
    }
}

static void jkt_read_bytes(FILE *file, void *data, uint64_t byte_size) {
    if (byte_size == 0) {
        return;
    }
    if (fread(data, 1, (size_t)byte_size, file) != (size_t)byte_size) {
        jkt_runtime_error("runtime error: lecture fichier .jkm incomplete");
    }
}

void jkt_model_save_begin(const char *path, const char *model_type) {
    if (path == NULL || model_type == NULL) {
        jkt_runtime_error("runtime error: save_model chemin/type null");
    }
    FILE *file = fopen(path, "wb");
    if (file == NULL) {
        jkt_runtime_error("runtime error: ouverture .jkm en ecriture impossible");
    }
    fprintf(file, "JKM1\nMODEL %s\n", model_type);
    fclose(file);
    jkt_model_save_calls++;
}

void jkt_model_save_tensor(const char *path, const char *field_name,
                           const jkt_tensor_desc *tensor) {
    if (path == NULL || field_name == NULL || tensor == NULL) {
        jkt_runtime_error("runtime error: save_model Tensor null");
    }
    jkt_tensor_require_data(tensor, "save_model");
    FILE *file = fopen(path, "ab");
    if (file == NULL) {
        jkt_runtime_error("runtime error: ouverture .jkm en ajout impossible");
    }

    const char *pattern = tensor->pattern == NULL ? "-" : tensor->pattern;
    uint64_t data_bytes = jkt_tensor_payload_byte_size(tensor);
    int64_t index_count = jkt_sparse_index_count(tensor);
    int64_t indptr_count = jkt_sparse_indptr_count(tensor);

    fprintf(file, "TENSOR %s %d %d %lld %lld %lld %s\n",
            field_name,
            (int)tensor->dtype,
            (int)tensor->storage,
            (long long)tensor->rank,
            (long long)tensor->element_count,
            (long long)tensor->nnz,
            pattern);
    fprintf(file, "SHAPE");
    for (int64_t i = 0; i < tensor->rank; i++) {
        fprintf(file, " %lld", (long long)tensor->shape[i]);
    }
    fputc('\n', file);
    fprintf(file, "STRIDES");
    for (int64_t i = 0; i < tensor->rank; i++) {
        fprintf(file, " %lld", (long long)tensor->strides[i]);
    }
    fputc('\n', file);
    fprintf(file, "DATA %llu\n", (unsigned long long)data_bytes);
    jkt_write_bytes(file, tensor->data, data_bytes,
                    "runtime error: save_model Tensor data null");
    fputc('\n', file);
    fprintf(file, "INDICES %lld\n", (long long)index_count);
    jkt_write_bytes(file, tensor->indices,
                    (uint64_t)index_count * sizeof(int64_t),
                    "runtime error: save_model SparseTensor indices null");
    fputc('\n', file);
    fprintf(file, "INDPTR %lld\n", (long long)indptr_count);
    jkt_write_bytes(file, tensor->indptr,
                    (uint64_t)indptr_count * sizeof(int64_t),
                    "runtime error: save_model SparseTensor indptr null");
    fputc('\n', file);
    fprintf(file, "ENDTENSOR\n");
    fclose(file);
}

void jkt_model_save_end(const char *path) {
    if (path == NULL) {
        jkt_runtime_error("runtime error: save_model chemin null");
    }
    FILE *file = fopen(path, "ab");
    if (file == NULL) {
        jkt_runtime_error("runtime error: ouverture .jkm en finalisation impossible");
    }
    fprintf(file, "END\n");
    fclose(file);
}

static int jkt_model_file_was_loaded(const char *path) {
    for (jkt_loaded_model_file *entry = jkt_loaded_model_files; entry != NULL;
         entry = entry->next) {
        if (strcmp(entry->path, path) == 0) {
            return 1;
        }
    }
    return 0;
}

static void jkt_model_mark_file_loaded(const char *path) {
    jkt_loaded_model_file *entry =
        (jkt_loaded_model_file *)calloc(1, sizeof(jkt_loaded_model_file));
    if (entry == NULL) {
        jkt_runtime_error("runtime error: cache .jkm impossible");
    }
    entry->path = jkt_string_clone(path);
    entry->next = jkt_loaded_model_files;
    jkt_loaded_model_files = entry;
}

static jkt_cached_tensor *jkt_model_find_cached_tensor(const char *path,
                                                       const char *model_type,
                                                       const char *field_name) {
    for (jkt_cached_tensor *entry = jkt_model_cache; entry != NULL; entry = entry->next) {
        if (strcmp(entry->path, path) == 0 &&
            strcmp(entry->model_type, model_type) == 0 &&
            strcmp(entry->field_name, field_name) == 0) {
            return entry;
        }
    }
    return NULL;
}

static void jkt_model_cache_tensor(const char *path, const char *model_type,
                                   const char *field_name, jkt_tensor_desc *tensor) {
    jkt_cached_tensor *entry =
        (jkt_cached_tensor *)calloc(1, sizeof(jkt_cached_tensor));
    if (entry == NULL) {
        jkt_runtime_error("runtime error: cache Tensor .jkm impossible");
    }
    entry->path = jkt_string_clone(path);
    entry->model_type = jkt_string_clone(model_type);
    entry->field_name = jkt_string_clone(field_name);
    entry->tensor = *tensor;
    entry->next = jkt_model_cache;
    jkt_model_cache = entry;
}

static void jkt_expect_newline(FILE *file) {
    int ch = fgetc(file);
    if (ch != '\n') {
        jkt_runtime_error("runtime error: format .jkm invalide");
    }
}

static void jkt_model_load_file_once(const char *path) {
    if (jkt_model_file_was_loaded(path)) {
        return;
    }

    FILE *file = fopen(path, "rb");
    if (file == NULL) {
        jkt_runtime_error("runtime error: ouverture .jkm en lecture impossible");
    }

    char magic[16] = {0};
    char model_tag[16] = {0};
    char model_type[128] = {0};
    if (fscanf(file, "%15s", magic) != 1 || strcmp(magic, "JKM1") != 0 ||
        fscanf(file, "%15s %127s", model_tag, model_type) != 2 ||
        strcmp(model_tag, "MODEL") != 0) {
        fclose(file);
        jkt_runtime_error("runtime error: fichier .jkm invalide");
    }

    for (;;) {
        char tag[32] = {0};
        int scanned = fscanf(file, "%31s", tag);
        if (scanned == EOF) {
            break;
        }
        if (scanned != 1) {
            fclose(file);
            jkt_runtime_error("runtime error: lecture .jkm impossible");
        }
        if (strcmp(tag, "END") == 0) {
            break;
        }
        if (strcmp(tag, "TENSOR") != 0) {
            fclose(file);
            jkt_runtime_error("runtime error: section .jkm inconnue");
        }

        char field_name[128] = {0};
        char pattern_buffer[64] = {0};
        long long rank = 0;
        long long element_count = 0;
        long long nnz = 0;
        jkt_tensor_desc tensor;
        memset(&tensor, 0, sizeof(tensor));
        if (fscanf(file, "%127s %d %d %lld %lld %lld %63s",
                   field_name,
                   &tensor.dtype,
                   &tensor.storage,
                   &rank,
                   &element_count,
                   &nnz,
                   pattern_buffer) != 7) {
            fclose(file);
            jkt_runtime_error("runtime error: entete Tensor .jkm invalide");
        }
        tensor.rank = (int64_t)rank;
        tensor.element_count = (int64_t)element_count;
        tensor.nnz = (int64_t)nnz;
        tensor.pattern =
            strcmp(pattern_buffer, "-") == 0 ? NULL : jkt_string_clone(pattern_buffer);
        if (tensor.rank < 0 || tensor.element_count < 0 || tensor.nnz < 0) {
            fclose(file);
            jkt_runtime_error("runtime error: dimensions .jkm invalides");
        }

        char shape_tag[16] = {0};
        if (fscanf(file, "%15s", shape_tag) != 1 || strcmp(shape_tag, "SHAPE") != 0) {
            fclose(file);
            jkt_runtime_error("runtime error: shape .jkm absente");
        }
        int64_t *shape = jkt_tensor_i64_array_alloc(tensor.rank);
        for (int64_t i = 0; i < tensor.rank; i++) {
            long long dimension = 0;
            if (fscanf(file, "%lld", &dimension) != 1) {
                fclose(file);
                jkt_runtime_error("runtime error: shape .jkm invalide");
            }
            shape[i] = (int64_t)dimension;
        }
        tensor.shape = shape;

        char strides_tag[16] = {0};
        if (fscanf(file, "%15s", strides_tag) != 1 ||
            strcmp(strides_tag, "STRIDES") != 0) {
            fclose(file);
            jkt_runtime_error("runtime error: strides .jkm absents");
        }
        int64_t *strides = jkt_tensor_i64_array_alloc(tensor.rank);
        for (int64_t i = 0; i < tensor.rank; i++) {
            long long stride = 0;
            if (fscanf(file, "%lld", &stride) != 1) {
                fclose(file);
                jkt_runtime_error("runtime error: strides .jkm invalides");
            }
            strides[i] = (int64_t)stride;
        }
        tensor.strides = strides;

        char data_tag[16] = {0};
        unsigned long long data_bytes = 0;
        if (fscanf(file, "%15s %llu", data_tag, &data_bytes) != 2 ||
            strcmp(data_tag, "DATA") != 0) {
            fclose(file);
            jkt_runtime_error("runtime error: data .jkm absent");
        }
        jkt_expect_newline(file);
        tensor.data = data_bytes > 0 ? jkt_tensor_alloc((int64_t)data_bytes) : NULL;
        jkt_read_bytes(file, tensor.data, (uint64_t)data_bytes);
        jkt_expect_newline(file);

        char indices_tag[16] = {0};
        long long index_count = 0;
        if (fscanf(file, "%15s %lld", indices_tag, &index_count) != 2 ||
            strcmp(indices_tag, "INDICES") != 0 || index_count < 0) {
            fclose(file);
            jkt_runtime_error("runtime error: indices .jkm invalides");
        }
        jkt_expect_newline(file);
        tensor.indices = index_count > 0 ? jkt_tensor_i64_array_alloc(index_count) : NULL;
        jkt_read_bytes(file, tensor.indices, (uint64_t)index_count * sizeof(int64_t));
        jkt_expect_newline(file);

        char indptr_tag[16] = {0};
        long long indptr_count = 0;
        if (fscanf(file, "%15s %lld", indptr_tag, &indptr_count) != 2 ||
            strcmp(indptr_tag, "INDPTR") != 0 || indptr_count < 0) {
            fclose(file);
            jkt_runtime_error("runtime error: indptr .jkm invalide");
        }
        jkt_expect_newline(file);
        tensor.indptr = indptr_count > 0 ? jkt_tensor_i64_array_alloc(indptr_count) : NULL;
        jkt_read_bytes(file, tensor.indptr, (uint64_t)indptr_count * sizeof(int64_t));
        jkt_expect_newline(file);

        char end_tag[16] = {0};
        if (fscanf(file, "%15s", end_tag) != 1 || strcmp(end_tag, "ENDTENSOR") != 0) {
            fclose(file);
            jkt_runtime_error("runtime error: fin Tensor .jkm absente");
        }
        jkt_model_cache_tensor(path, model_type, field_name, &tensor);
    }

    fclose(file);
    jkt_model_mark_file_loaded(path);
    jkt_model_file_loads++;
}

void jkt_model_load_tensor_cached(const char *path, const char *model_type,
                                  const char *field_name, jkt_tensor_desc *dest) {
    if (path == NULL || model_type == NULL || field_name == NULL || dest == NULL) {
        jkt_runtime_error("runtime error: load_model argument null");
    }
    jkt_model_load_file_once(path);
    jkt_cached_tensor *entry =
        jkt_model_find_cached_tensor(path, model_type, field_name);
    if (entry == NULL) {
        jkt_runtime_error("runtime error: poids .jkm manquant pour le champ demande");
    }
    jkt_model_cache_hits++;
    jkt_tensor_copy(dest, &entry->tensor);
}

void jkt_tensor_assign(jkt_tensor_desc *dest, const jkt_tensor_desc *source) {
    if (dest == NULL || source == NULL) {
        jkt_runtime_error("runtime error: assignation Tensor null");
    }
    if (source->data == NULL) {
        jkt_runtime_error("runtime error: assignation Tensor source null");
    }
    if (dest == source || dest->data == source->data) {
        return;
    }

    jkt_tensor_require_compatible(dest, source);
    if (source->storage == JKT_STORAGE_SPARSE) {
        jkt_tensor_copy(dest, source);
        jkt_tensor_assign_calls++;
        return;
    }
    jkt_tensor_retain((jkt_tensor_desc *)source);
    jkt_tensor_release(dest);
    *dest = *source;
    jkt_tensor_assign_calls++;
}

static void jkt_tensor_print_value(const jkt_tensor_desc *tensor, int64_t index) {
    switch (tensor->dtype) {
    case JKT_DTYPE_I4:
    case JKT_DTYPE_I8:
        jkt_print_i64(((int8_t *)tensor->data)[index]);
        break;
    case JKT_DTYPE_I16:
        jkt_print_i64(((int16_t *)tensor->data)[index]);
        break;
    case JKT_DTYPE_I32:
        jkt_print_i64(((int32_t *)tensor->data)[index]);
        break;
    case JKT_DTYPE_I64:
        jkt_print_i64(((int64_t *)tensor->data)[index]);
        break;
    case JKT_DTYPE_U8:
        jkt_print_u64(((uint8_t *)tensor->data)[index]);
        break;
    case JKT_DTYPE_U16:
        jkt_print_u64(((uint16_t *)tensor->data)[index]);
        break;
    case JKT_DTYPE_U32:
        jkt_print_u64(((uint32_t *)tensor->data)[index]);
        break;
    case JKT_DTYPE_U64:
        jkt_print_u64(((uint64_t *)tensor->data)[index]);
        break;
    case JKT_DTYPE_F4:
    case JKT_DTYPE_F8:
    case JKT_DTYPE_F16:
    case JKT_DTYPE_F32:
        jkt_print_f64(((float *)tensor->data)[index]);
        break;
    case JKT_DTYPE_F64:
        jkt_print_f64(((double *)tensor->data)[index]);
        break;
    default:
        jkt_runtime_error("runtime error: dtype Tensor inconnu");
    }
}

static void jkt_tensor_print_zero(int32_t dtype) {
    switch (dtype) {
    case JKT_DTYPE_F4:
    case JKT_DTYPE_F8:
    case JKT_DTYPE_F16:
    case JKT_DTYPE_F32:
    case JKT_DTYPE_F64:
        jkt_print_f64(0.0);
        break;
    case JKT_DTYPE_U8:
    case JKT_DTYPE_U16:
    case JKT_DTYPE_U32:
    case JKT_DTYPE_U64:
        jkt_print_u64(0);
        break;
    default:
        jkt_print_i64(0);
        break;
    }
}

static int64_t jkt_sparse_find_nnz_index(const jkt_tensor_desc *tensor,
                                         int64_t flat_index) {
    for (int64_t i = 0; i < tensor->nnz; i++) {
        if (jkt_sparse_flat_index_2d(tensor, i) == flat_index) {
            return i;
        }
    }
    return -1;
}

void jkt_tensor_print(const jkt_tensor_desc *tensor) {
    if (tensor == NULL) {
        jkt_runtime_error("runtime error: Tensor null");
    }

    if (jkt_tensor_is_sparse_real(tensor) || jkt_tensor_is_sparse_debug(tensor)) {
        printf("SparseTensor<%s, shape=[", jkt_dtype_name(tensor->dtype));
    } else {
        printf("Tensor<%s, shape=[", jkt_dtype_name(tensor->dtype));
    }
    for (int64_t i = 0; i < tensor->rank; i++) {
        if (i > 0) {
            printf(", ");
        }
        printf("%lld", (long long)tensor->shape[i]);
    }
    if (jkt_tensor_is_sparse_real(tensor) || jkt_tensor_is_sparse_debug(tensor)) {
        printf("], pattern=\"%s\">\n", tensor->pattern == NULL ? "" : tensor->pattern);
    } else {
        printf("]>\n");
    }

    for (int64_t i = 0; i < tensor->element_count; i++) {
        if (jkt_tensor_is_sparse_real(tensor)) {
            int64_t nnz_index = jkt_sparse_find_nnz_index(tensor, i);
            if (nnz_index >= 0) {
                jkt_tensor_print_value(tensor, nnz_index);
            } else {
                jkt_tensor_print_zero(tensor->dtype);
            }
        } else {
            jkt_tensor_print_value(tensor, i);
        }
    }
}

#define JKT_MATMUL_TYPED(TYPE)                                                 \
    do {                                                                       \
        TYPE *d = (TYPE *)dest->data;                                          \
        const TYPE *l = (const TYPE *)left->data;                              \
        const TYPE *r = (const TYPE *)right->data;                             \
        for (int64_t row = 0; row < rows; row++) {                             \
            for (int64_t col = 0; col < cols; col++) {                         \
                TYPE acc = 0;                                                  \
                for (int64_t k = 0; k < shared; k++) {                         \
                    acc = (TYPE)(acc + (TYPE)(l[row * shared + k] *            \
                                             r[k * right_cols + col]));        \
                }                                                              \
                d[row * cols + col] = acc;                                     \
            }                                                                  \
        }                                                                      \
    } while (0)

#define JKT_SPARSE_DENSE_MATMUL_TYPED(TYPE)                                    \
    do {                                                                       \
        TYPE *d = (TYPE *)dest->data;                                          \
        const TYPE *values = (const TYPE *)left->data;                         \
        const TYPE *r = (const TYPE *)right->data;                             \
        memset(d, 0, (size_t)((uint64_t)dest->element_count * sizeof(TYPE)));  \
        for (int64_t nz = 0; nz < left->nnz; nz++) {                           \
            int64_t flat = jkt_sparse_flat_index_2d(left, nz);                 \
            int64_t row = flat / left->shape[1];                               \
            int64_t k = flat % left->shape[1];                                 \
            TYPE value = values[nz];                                           \
            for (int64_t col = 0; col < cols; col++) {                         \
                d[row * cols + col] =                                          \
                    (TYPE)(d[row * cols + col] +                               \
                           (TYPE)(value * r[k * right_cols + col]));           \
            }                                                                  \
        }                                                                      \
    } while (0)

#define JKT_DENSE_SPARSE_MATMUL_TYPED(TYPE)                                    \
    do {                                                                       \
        TYPE *d = (TYPE *)dest->data;                                          \
        const TYPE *l = (const TYPE *)left->data;                              \
        const TYPE *values = (const TYPE *)right->data;                        \
        memset(d, 0, (size_t)((uint64_t)dest->element_count * sizeof(TYPE)));  \
        for (int64_t nz = 0; nz < right->nnz; nz++) {                          \
            int64_t flat = jkt_sparse_flat_index_2d(right, nz);                \
            int64_t k = flat / right->shape[1];                                \
            int64_t col = flat % right->shape[1];                              \
            TYPE value = values[nz];                                           \
            for (int64_t row = 0; row < rows; row++) {                         \
                d[row * cols + col] =                                          \
                    (TYPE)(d[row * cols + col] +                               \
                           (TYPE)(l[row * shared + k] * value));               \
            }                                                                  \
        }                                                                      \
    } while (0)

#define JKT_SPARSE_SPARSE_MATMUL_TYPED(TYPE)                                   \
    do {                                                                       \
        TYPE *d = (TYPE *)dest->data;                                          \
        const TYPE *left_values = (const TYPE *)left->data;                    \
        const TYPE *right_values = (const TYPE *)right->data;                  \
        memset(d, 0, (size_t)((uint64_t)dest->element_count * sizeof(TYPE)));  \
        for (int64_t left_nz = 0; left_nz < left->nnz; left_nz++) {            \
            int64_t left_flat = jkt_sparse_flat_index_2d(left, left_nz);       \
            int64_t row = left_flat / left->shape[1];                          \
            int64_t k = left_flat % left->shape[1];                            \
            TYPE left_value = left_values[left_nz];                            \
            for (int64_t right_nz = 0; right_nz < right->nnz; right_nz++) {    \
                int64_t right_flat = jkt_sparse_flat_index_2d(right, right_nz);\
                int64_t right_row = right_flat / right->shape[1];              \
                if (right_row != k) {                                          \
                    continue;                                                  \
                }                                                              \
                int64_t col = right_flat % right->shape[1];                    \
                d[row * cols + col] =                                          \
                    (TYPE)(d[row * cols + col] +                               \
                           (TYPE)(left_value * right_values[right_nz]));       \
            }                                                                  \
        }                                                                      \
    } while (0)

void jkt_tensor_matmul(jkt_tensor_desc *dest, const jkt_tensor_desc *left,
                       const jkt_tensor_desc *right) {
    jkt_tensor_require_data(dest, "matmul");
    jkt_tensor_require_data(left, "matmul");
    jkt_tensor_require_data(right, "matmul");
    if (dest->rank != 2 || left->rank != 2 || right->rank != 2) {
        jkt_runtime_error("runtime error: matmul attend des Tensor 2D");
    }
    if (left->dtype != right->dtype || dest->dtype != left->dtype) {
        jkt_runtime_error("runtime error: matmul dtype incompatible");
    }
    if (left->shape[1] != right->shape[0]) {
        jkt_runtime_error("runtime error: matmul shapes incompatibles");
    }
    if (dest->shape[0] != left->shape[0] || dest->shape[1] != right->shape[1]) {
        jkt_runtime_error("runtime error: shape destination matmul invalide");
    }

    int64_t cols = dest->shape[1];
    int64_t shared = left->shape[1];
    int64_t right_cols = right->shape[1];
    int64_t rows = dest->shape[0];
    int left_sparse = jkt_tensor_is_sparse_real(left);
    int right_sparse = jkt_tensor_is_sparse_real(right);

    if (left_sparse && right_sparse) {
        switch (dest->dtype) {
        case JKT_DTYPE_I4:
        case JKT_DTYPE_I8:
            JKT_SPARSE_SPARSE_MATMUL_TYPED(int8_t);
            break;
        case JKT_DTYPE_I16:
            JKT_SPARSE_SPARSE_MATMUL_TYPED(int16_t);
            break;
        case JKT_DTYPE_I32:
            JKT_SPARSE_SPARSE_MATMUL_TYPED(int32_t);
            break;
        case JKT_DTYPE_I64:
            JKT_SPARSE_SPARSE_MATMUL_TYPED(int64_t);
            break;
        case JKT_DTYPE_U8:
            JKT_SPARSE_SPARSE_MATMUL_TYPED(uint8_t);
            break;
        case JKT_DTYPE_U16:
            JKT_SPARSE_SPARSE_MATMUL_TYPED(uint16_t);
            break;
        case JKT_DTYPE_U32:
            JKT_SPARSE_SPARSE_MATMUL_TYPED(uint32_t);
            break;
        case JKT_DTYPE_U64:
            JKT_SPARSE_SPARSE_MATMUL_TYPED(uint64_t);
            break;
        case JKT_DTYPE_F4:
        case JKT_DTYPE_F8:
        case JKT_DTYPE_F16:
        case JKT_DTYPE_F32:
            JKT_SPARSE_SPARSE_MATMUL_TYPED(float);
            break;
        case JKT_DTYPE_F64:
            JKT_SPARSE_SPARSE_MATMUL_TYPED(double);
            break;
        default:
            jkt_runtime_error("runtime error: matmul dtype inconnu");
        }
        return;
    }

    if (left_sparse) {
        switch (dest->dtype) {
        case JKT_DTYPE_I4:
        case JKT_DTYPE_I8:
            JKT_SPARSE_DENSE_MATMUL_TYPED(int8_t);
            break;
        case JKT_DTYPE_I16:
            JKT_SPARSE_DENSE_MATMUL_TYPED(int16_t);
            break;
        case JKT_DTYPE_I32:
            JKT_SPARSE_DENSE_MATMUL_TYPED(int32_t);
            break;
        case JKT_DTYPE_I64:
            JKT_SPARSE_DENSE_MATMUL_TYPED(int64_t);
            break;
        case JKT_DTYPE_U8:
            JKT_SPARSE_DENSE_MATMUL_TYPED(uint8_t);
            break;
        case JKT_DTYPE_U16:
            JKT_SPARSE_DENSE_MATMUL_TYPED(uint16_t);
            break;
        case JKT_DTYPE_U32:
            JKT_SPARSE_DENSE_MATMUL_TYPED(uint32_t);
            break;
        case JKT_DTYPE_U64:
            JKT_SPARSE_DENSE_MATMUL_TYPED(uint64_t);
            break;
        case JKT_DTYPE_F4:
        case JKT_DTYPE_F8:
        case JKT_DTYPE_F16:
        case JKT_DTYPE_F32:
            JKT_SPARSE_DENSE_MATMUL_TYPED(float);
            break;
        case JKT_DTYPE_F64:
            JKT_SPARSE_DENSE_MATMUL_TYPED(double);
            break;
        default:
            jkt_runtime_error("runtime error: matmul dtype inconnu");
        }
        return;
    }

    if (right_sparse) {
        switch (dest->dtype) {
        case JKT_DTYPE_I4:
        case JKT_DTYPE_I8:
            JKT_DENSE_SPARSE_MATMUL_TYPED(int8_t);
            break;
        case JKT_DTYPE_I16:
            JKT_DENSE_SPARSE_MATMUL_TYPED(int16_t);
            break;
        case JKT_DTYPE_I32:
            JKT_DENSE_SPARSE_MATMUL_TYPED(int32_t);
            break;
        case JKT_DTYPE_I64:
            JKT_DENSE_SPARSE_MATMUL_TYPED(int64_t);
            break;
        case JKT_DTYPE_U8:
            JKT_DENSE_SPARSE_MATMUL_TYPED(uint8_t);
            break;
        case JKT_DTYPE_U16:
            JKT_DENSE_SPARSE_MATMUL_TYPED(uint16_t);
            break;
        case JKT_DTYPE_U32:
            JKT_DENSE_SPARSE_MATMUL_TYPED(uint32_t);
            break;
        case JKT_DTYPE_U64:
            JKT_DENSE_SPARSE_MATMUL_TYPED(uint64_t);
            break;
        case JKT_DTYPE_F4:
        case JKT_DTYPE_F8:
        case JKT_DTYPE_F16:
        case JKT_DTYPE_F32:
            JKT_DENSE_SPARSE_MATMUL_TYPED(float);
            break;
        case JKT_DTYPE_F64:
            JKT_DENSE_SPARSE_MATMUL_TYPED(double);
            break;
        default:
            jkt_runtime_error("runtime error: matmul dtype inconnu");
        }
        return;
    }

    switch (dest->dtype) {
    case JKT_DTYPE_I4:
    case JKT_DTYPE_I8:
        JKT_MATMUL_TYPED(int8_t);
        break;
    case JKT_DTYPE_I16:
        JKT_MATMUL_TYPED(int16_t);
        break;
    case JKT_DTYPE_I32:
        JKT_MATMUL_TYPED(int32_t);
        break;
    case JKT_DTYPE_I64:
        JKT_MATMUL_TYPED(int64_t);
        break;
    case JKT_DTYPE_U8:
        JKT_MATMUL_TYPED(uint8_t);
        break;
    case JKT_DTYPE_U16:
        JKT_MATMUL_TYPED(uint16_t);
        break;
    case JKT_DTYPE_U32:
        JKT_MATMUL_TYPED(uint32_t);
        break;
    case JKT_DTYPE_U64:
        JKT_MATMUL_TYPED(uint64_t);
        break;
    case JKT_DTYPE_F4:
    case JKT_DTYPE_F8:
    case JKT_DTYPE_F16:
    case JKT_DTYPE_F32:
        JKT_MATMUL_TYPED(float);
        break;
    case JKT_DTYPE_F64:
        JKT_MATMUL_TYPED(double);
        break;
    default:
        jkt_runtime_error("runtime error: matmul dtype inconnu");
    }
}

#define JKT_RELU_SIGNED(TYPE)                                                  \
    do {                                                                       \
        TYPE *d = (TYPE *)dest->data;                                          \
        const TYPE *x = (const TYPE *)input->data;                             \
        for (int64_t i = 0; i < dest->element_count; i++) {                    \
            d[i] = x[i] > 0 ? x[i] : 0;                                        \
        }                                                                      \
    } while (0)

#define JKT_RELU_UNSIGNED(TYPE)                                                \
    do {                                                                       \
        TYPE *d = (TYPE *)dest->data;                                          \
        const TYPE *x = (const TYPE *)input->data;                             \
        for (int64_t i = 0; i < dest->element_count; i++) {                    \
            d[i] = x[i];                                                       \
        }                                                                      \
    } while (0)

#define JKT_SPARSE_RELU_SIGNED(TYPE)                                           \
    do {                                                                       \
        TYPE *d = (TYPE *)dest->data;                                          \
        const TYPE *x = (const TYPE *)input->data;                             \
        for (int64_t i = 0; i < input->nnz; i++) {                             \
            d[i] = x[i] > 0 ? x[i] : 0;                                        \
        }                                                                      \
    } while (0)

#define JKT_SPARSE_RELU_UNSIGNED(TYPE)                                         \
    do {                                                                       \
        TYPE *d = (TYPE *)dest->data;                                          \
        const TYPE *x = (const TYPE *)input->data;                             \
        for (int64_t i = 0; i < input->nnz; i++) {                             \
            d[i] = x[i];                                                       \
        }                                                                      \
    } while (0)

static void jkt_sparse_prepare_like(jkt_tensor_desc *dest,
                                    const jkt_tensor_desc *input) {
    jkt_tensor_free(dest->data);
    dest->data = NULL;
    free(dest->indices);
    free(dest->indptr);
    dest->indices = NULL;
    dest->indptr = NULL;
    dest->storage = JKT_STORAGE_SPARSE;
    dest->pattern = input->pattern;
    dest->nnz = input->nnz;

    if (input->nnz > 0) {
        uint64_t value_size = (uint64_t)input->nnz * jkt_dtype_size(input->dtype);
        dest->data = jkt_tensor_alloc((int64_t)value_size);
        int64_t index_count =
            input->pattern != NULL && strcmp(input->pattern, "csr") == 0
                ? input->nnz
                : input->nnz * 2;
        dest->indices = (int64_t *)calloc((size_t)index_count, sizeof(int64_t));
        if (dest->indices == NULL) {
            jkt_runtime_error("runtime error: allocation indices sparse relu impossible");
        }
        memcpy(dest->indices, input->indices,
               (size_t)index_count * sizeof(int64_t));
    }

    if (input->pattern != NULL && strcmp(input->pattern, "csr") == 0) {
        int64_t indptr_count = input->shape[0] + 1;
        dest->indptr = (int64_t *)calloc((size_t)indptr_count, sizeof(int64_t));
        if (dest->indptr == NULL) {
            jkt_runtime_error("runtime error: allocation indptr sparse relu impossible");
        }
        memcpy(dest->indptr, input->indptr, (size_t)indptr_count * sizeof(int64_t));
    }
}

void jkt_tensor_relu(jkt_tensor_desc *dest, const jkt_tensor_desc *input) {
    jkt_tensor_require_data(dest, "relu");
    jkt_tensor_require_data(input, "relu");
    if (dest->dtype != input->dtype) {
        jkt_runtime_error("runtime error: relu dtype incompatible");
    }
    jkt_tensor_require_same_shape(dest, input, "relu");

    if (jkt_tensor_is_sparse_real(input)) {
        jkt_sparse_prepare_like(dest, input);
        if (input->nnz == 0) {
            return;
        }
        switch (dest->dtype) {
        case JKT_DTYPE_I4:
        case JKT_DTYPE_I8:
            JKT_SPARSE_RELU_SIGNED(int8_t);
            break;
        case JKT_DTYPE_I16:
            JKT_SPARSE_RELU_SIGNED(int16_t);
            break;
        case JKT_DTYPE_I32:
            JKT_SPARSE_RELU_SIGNED(int32_t);
            break;
        case JKT_DTYPE_I64:
            JKT_SPARSE_RELU_SIGNED(int64_t);
            break;
        case JKT_DTYPE_U8:
            JKT_SPARSE_RELU_UNSIGNED(uint8_t);
            break;
        case JKT_DTYPE_U16:
            JKT_SPARSE_RELU_UNSIGNED(uint16_t);
            break;
        case JKT_DTYPE_U32:
            JKT_SPARSE_RELU_UNSIGNED(uint32_t);
            break;
        case JKT_DTYPE_U64:
            JKT_SPARSE_RELU_UNSIGNED(uint64_t);
            break;
        case JKT_DTYPE_F4:
        case JKT_DTYPE_F8:
        case JKT_DTYPE_F16:
        case JKT_DTYPE_F32:
            JKT_SPARSE_RELU_SIGNED(float);
            break;
        case JKT_DTYPE_F64:
            JKT_SPARSE_RELU_SIGNED(double);
            break;
        default:
            jkt_runtime_error("runtime error: relu dtype inconnu");
        }
        return;
    }

    switch (dest->dtype) {
    case JKT_DTYPE_I4:
    case JKT_DTYPE_I8:
        JKT_RELU_SIGNED(int8_t);
        break;
    case JKT_DTYPE_I16:
        JKT_RELU_SIGNED(int16_t);
        break;
    case JKT_DTYPE_I32:
        JKT_RELU_SIGNED(int32_t);
        break;
    case JKT_DTYPE_I64:
        JKT_RELU_SIGNED(int64_t);
        break;
    case JKT_DTYPE_U8:
        JKT_RELU_UNSIGNED(uint8_t);
        break;
    case JKT_DTYPE_U16:
        JKT_RELU_UNSIGNED(uint16_t);
        break;
    case JKT_DTYPE_U32:
        JKT_RELU_UNSIGNED(uint32_t);
        break;
    case JKT_DTYPE_U64:
        JKT_RELU_UNSIGNED(uint64_t);
        break;
    case JKT_DTYPE_F4:
    case JKT_DTYPE_F8:
    case JKT_DTYPE_F16:
    case JKT_DTYPE_F32:
        JKT_RELU_SIGNED(float);
        break;
    case JKT_DTYPE_F64:
        JKT_RELU_SIGNED(double);
        break;
    default:
        jkt_runtime_error("runtime error: relu dtype inconnu");
    }

    if (dest->storage == JKT_STORAGE_SPARSE) {
        jkt_sparse_finalize(dest);
    }
}

void jkt_tensor_matmul_relu(jkt_tensor_desc *dest, const jkt_tensor_desc *left,
                            const jkt_tensor_desc *right) {
    jkt_tensor_matmul(dest, left, right);
    jkt_tensor_relu(dest, dest);
}

void jkt_tensor_softmax(jkt_tensor_desc *dest, const jkt_tensor_desc *input);

void jkt_tensor_matmul_relu_softmax(jkt_tensor_desc *dest,
                                    const jkt_tensor_desc *left,
                                    const jkt_tensor_desc *right) {
    jkt_tensor_matmul(dest, left, right);
    jkt_tensor_relu(dest, dest);
    jkt_tensor_softmax(dest, dest);
}

void jkt_tensor_softmax(jkt_tensor_desc *dest, const jkt_tensor_desc *input) {
    jkt_tensor_require_data(dest, "softmax");
    jkt_tensor_require_data(input, "softmax");
    if (dest->dtype != input->dtype) {
        jkt_runtime_error("runtime error: softmax dtype incompatible");
    }
    jkt_tensor_require_same_shape(dest, input, "softmax");
    if (dest->dtype != JKT_DTYPE_F32 && dest->dtype != JKT_DTYPE_F64) {
        jkt_runtime_error("runtime error: softmax attend Float32 ou Float64");
    }

    if (jkt_tensor_is_sparse_real(input)) {
        jkt_sparse_prepare_like(dest, input);
        if (input->nnz == 0) {
            return;
        }

        double sum = 0.0;
        for (int64_t i = 0; i < input->nnz; i++) {
            double value = dest->dtype == JKT_DTYPE_F32
                               ? (double)((const float *)input->data)[i]
                               : ((const double *)input->data)[i];
            sum += exp(value);
        }

        for (int64_t i = 0; i < input->nnz; i++) {
            double value = dest->dtype == JKT_DTYPE_F32
                               ? (double)((const float *)input->data)[i]
                               : ((const double *)input->data)[i];
            double normalized = exp(value) / sum;
            if (dest->dtype == JKT_DTYPE_F32) {
                ((float *)dest->data)[i] = (float)normalized;
            } else {
                ((double *)dest->data)[i] = normalized;
            }
        }
        return;
    }

    double sum = 0.0;
    for (int64_t i = 0; i < input->element_count; i++) {
        double value = dest->dtype == JKT_DTYPE_F32
                           ? (double)((const float *)input->data)[i]
                           : ((const double *)input->data)[i];
        sum += exp(value);
    }

    for (int64_t i = 0; i < dest->element_count; i++) {
        double value = dest->dtype == JKT_DTYPE_F32
                           ? (double)((const float *)input->data)[i]
                           : ((const double *)input->data)[i];
        double normalized = exp(value) / sum;
        if (dest->dtype == JKT_DTYPE_F32) {
            ((float *)dest->data)[i] = (float)normalized;
        } else {
            ((double *)dest->data)[i] = normalized;
        }
    }
}

void jkt_print_bool(uint8_t value) {
    puts(value ? "true" : "false");
}

void jkt_print_char(uint32_t value) {
    if (value <= 0x7f) {
        putchar((int)value);
    } else {
        printf("U+%04X", value);
    }
    putchar('\n');
    jkt_flush_stdout();
}

void jkt_print_i64(int64_t value) {
    printf("%lld\n", (long long)value);
}

void jkt_print_u64(uint64_t value) {
    printf("%llu\n", (unsigned long long)value);
}

void jkt_print_f64(double value) {
    printf("%f\n", value);
}

void jkt_print_string(const char *value) {
    puts(value == NULL ? "" : value);
}

static void jkt_prompt(const char *prompt) {
    if (prompt != NULL) {
        fputs(prompt, stdout);
    }
    jkt_flush_stdout();
}

int8_t jkt_read_i8(const char *prompt) {
    signed char value = 0;
    jkt_prompt(prompt);
    if (scanf("%hhd", &value) != 1) {
        jkt_runtime_error("runtime error: lecture utilisateur invalide");
    }
    return value;
}

int16_t jkt_read_i16(const char *prompt) {
    short value = 0;
    jkt_prompt(prompt);
    if (scanf("%hd", &value) != 1) {
        jkt_runtime_error("runtime error: lecture utilisateur invalide");
    }
    return value;
}

int32_t jkt_read_i32(const char *prompt) {
    int value = 0;
    jkt_prompt(prompt);
    if (scanf("%d", &value) != 1) {
        jkt_runtime_error("runtime error: lecture utilisateur invalide");
    }
    return value;
}

int64_t jkt_read_i64(const char *prompt) {
    long long value = 0;
    jkt_prompt(prompt);
    if (scanf("%lld", &value) != 1) {
        jkt_runtime_error("runtime error: lecture utilisateur invalide");
    }
    return value;
}

uint8_t jkt_read_u8(const char *prompt) {
    unsigned char value = 0;
    jkt_prompt(prompt);
    if (scanf("%hhu", &value) != 1) {
        jkt_runtime_error("runtime error: lecture utilisateur invalide");
    }
    return value;
}

uint16_t jkt_read_u16(const char *prompt) {
    unsigned short value = 0;
    jkt_prompt(prompt);
    if (scanf("%hu", &value) != 1) {
        jkt_runtime_error("runtime error: lecture utilisateur invalide");
    }
    return value;
}

uint32_t jkt_read_u32(const char *prompt) {
    unsigned int value = 0;
    jkt_prompt(prompt);
    if (scanf("%u", &value) != 1) {
        jkt_runtime_error("runtime error: lecture utilisateur invalide");
    }
    return value;
}

uint64_t jkt_read_u64(const char *prompt) {
    unsigned long long value = 0;
    jkt_prompt(prompt);
    if (scanf("%llu", &value) != 1) {
        jkt_runtime_error("runtime error: lecture utilisateur invalide");
    }
    return value;
}

float jkt_read_f32(const char *prompt) {
    float value = 0.0f;
    jkt_prompt(prompt);
    if (scanf("%f", &value) != 1) {
        jkt_runtime_error("runtime error: lecture utilisateur invalide");
    }
    return value;
}

double jkt_read_f64(const char *prompt) {
    double value = 0.0;
    jkt_prompt(prompt);
    if (scanf("%lf", &value) != 1) {
        jkt_runtime_error("runtime error: lecture utilisateur invalide");
    }
    return value;
}

uint8_t jkt_read_bool(const char *prompt) {
    int value = 0;
    jkt_prompt(prompt);
    if (scanf("%d", &value) != 1) {
        jkt_runtime_error("runtime error: lecture utilisateur invalide");
    }
    return value != 0 ? 1 : 0;
}

uint32_t jkt_read_char(const char *prompt) {
    unsigned char value = 0;
    jkt_prompt(prompt);
    if (scanf(" %c", &value) != 1) {
        jkt_runtime_error("runtime error: lecture Char invalide");
    }
    return value;
}

char *jkt_read_string(const char *prompt) {
    static char buffer[256];
    jkt_prompt(prompt);
    if (scanf("%255s", buffer) != 1) {
        jkt_runtime_error("runtime error: lecture utilisateur invalide");
    }
    return buffer;
}
