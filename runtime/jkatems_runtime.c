#include <stdint.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    void *data;
    const int64_t *shape;
    const int64_t *strides;
    const char *pattern;
    int64_t rank;
    int64_t element_count;
    int32_t dtype;
    int32_t storage;
} jkt_tensor_desc;

typedef struct jkt_arena jkt_arena;

typedef struct jkt_tensor_allocation_header {
    uint64_t magic;
    uint64_t ref_count;
    uint64_t byte_size;
    struct jkt_tensor_allocation_header *next;
    jkt_arena *arena;
} jkt_tensor_allocation_header;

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
};

enum {
    JKT_STORAGE_DENSE = 0,
    JKT_STORAGE_SPARSE = 1,
};

#define JKT_TENSOR_ALLOCATION_MAGIC 0x4a4b54454d535431ULL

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
static jkt_arena jkt_default_arena = {0};

void jkt_print_i64(int64_t value);
void jkt_print_u64(uint64_t value);
void jkt_print_f64(double value);

static void jkt_flush_stdout(void) {
    fflush(stdout);
}

void jkt_runtime_error(const char *message) {
    fprintf(stderr, "%s\n", message);
    exit(1);
}

const char *jkt_runtime_version(void) {
    return "jkatems_runtime/0.1.0";
}

void jkt_runtime_diagnostics(void) {
    puts("jkatems_runtime/0.1.0");
    puts("features: tensor_alloc tensor_refcount tensor_assign tensor_arena tensor_print matmul relu softmax read print");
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
    printf("tensor_arena: cached_blocks=%llu cached_bytes=%llu system_allocations=%llu system_frees=%llu reuses=%llu\n",
           (unsigned long long)jkt_default_arena.cached_blocks,
           (unsigned long long)jkt_default_arena.cached_bytes,
           (unsigned long long)jkt_default_arena.system_allocations,
           (unsigned long long)jkt_default_arena.system_frees,
           (unsigned long long)jkt_default_arena.reuse_count);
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

void *jkt_tensor_alloc_in_arena(void *arena_ptr, uint64_t byte_size) {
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

void *jkt_tensor_alloc(uint64_t byte_size) {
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
    default:
        return "Unknown";
    }
}

static uint64_t jkt_dtype_size(int32_t dtype) {
    switch (dtype) {
    case JKT_DTYPE_I8:
    case JKT_DTYPE_U8:
        return 1;
    case JKT_DTYPE_I16:
    case JKT_DTYPE_U16:
        return 2;
    case JKT_DTYPE_I32:
    case JKT_DTYPE_U32:
    case JKT_DTYPE_F32:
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

static void jkt_tensor_require_compatible(const jkt_tensor_desc *dest,
                                          const jkt_tensor_desc *source) {
    if (dest->dtype != source->dtype) {
        jkt_runtime_error("runtime error: copie Tensor dtype incompatible");
    }
    if (dest->storage != source->storage) {
        jkt_runtime_error("runtime error: copie Tensor storage incompatible");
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

void jkt_tensor_copy(jkt_tensor_desc *dest, const jkt_tensor_desc *source) {
    if (dest == NULL || source == NULL) {
        jkt_runtime_error("runtime error: copie Tensor null");
    }
    if (dest->data == NULL || source->data == NULL) {
        jkt_runtime_error("runtime error: copie Tensor data null");
    }

    jkt_tensor_require_compatible(dest, source);

    uint64_t byte_size = (uint64_t)source->element_count * jkt_dtype_size(source->dtype);
    memcpy(dest->data, source->data, (size_t)byte_size);
    jkt_tensor_copy_calls++;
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
    jkt_tensor_retain((jkt_tensor_desc *)source);
    jkt_tensor_release(dest);
    *dest = *source;
    jkt_tensor_assign_calls++;
}

static void jkt_tensor_print_value(const jkt_tensor_desc *tensor, int64_t index) {
    switch (tensor->dtype) {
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

void jkt_tensor_print(const jkt_tensor_desc *tensor) {
    if (tensor == NULL) {
        jkt_runtime_error("runtime error: Tensor null");
    }

    if (tensor->storage == JKT_STORAGE_SPARSE) {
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
    if (tensor->storage == JKT_STORAGE_SPARSE) {
        printf("], pattern=\"%s\">\n", tensor->pattern == NULL ? "" : tensor->pattern);
    } else {
        printf("]>\n");
    }

    for (int64_t i = 0; i < tensor->element_count; i++) {
        jkt_tensor_print_value(tensor, i);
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

void jkt_tensor_matmul(jkt_tensor_desc *dest, const jkt_tensor_desc *left,
                       const jkt_tensor_desc *right) {
    if (dest == NULL || left == NULL || right == NULL) {
        jkt_runtime_error("runtime error: Tensor null dans matmul");
    }
    if (dest->rank != 2 || left->rank != 2 || right->rank != 2) {
        jkt_runtime_error("runtime error: matmul attend des Tensor 2D");
    }
    if (left->dtype != right->dtype || dest->dtype != left->dtype) {
        jkt_runtime_error("runtime error: matmul dtype incompatible");
    }

    int64_t rows = dest->shape[0];
    int64_t cols = dest->shape[1];
    int64_t shared = left->shape[1];
    int64_t right_cols = right->shape[1];

    switch (dest->dtype) {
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

void jkt_tensor_relu(jkt_tensor_desc *dest, const jkt_tensor_desc *input) {
    if (dest == NULL || input == NULL) {
        jkt_runtime_error("runtime error: Tensor null dans relu");
    }
    if (dest->dtype != input->dtype) {
        jkt_runtime_error("runtime error: relu dtype incompatible");
    }

    switch (dest->dtype) {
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
    case JKT_DTYPE_F32:
        JKT_RELU_SIGNED(float);
        break;
    case JKT_DTYPE_F64:
        JKT_RELU_SIGNED(double);
        break;
    default:
        jkt_runtime_error("runtime error: relu dtype inconnu");
    }
}

void jkt_tensor_softmax(jkt_tensor_desc *dest, const jkt_tensor_desc *input) {
    if (dest == NULL || input == NULL) {
        jkt_runtime_error("runtime error: Tensor null dans softmax");
    }
    if (dest->dtype != input->dtype) {
        jkt_runtime_error("runtime error: softmax dtype incompatible");
    }
    if (dest->dtype != JKT_DTYPE_F32 && dest->dtype != JKT_DTYPE_F64) {
        jkt_runtime_error("runtime error: softmax attend Float32 ou Float64");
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

char *jkt_read_string(const char *prompt) {
    static char buffer[256];
    jkt_prompt(prompt);
    if (scanf("%255s", buffer) != 1) {
        jkt_runtime_error("runtime error: lecture utilisateur invalide");
    }
    return buffer;
}
