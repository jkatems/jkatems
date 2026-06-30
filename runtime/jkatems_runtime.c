#include <stdint.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>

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
    puts("features: tensor_alloc tensor_print matmul relu softmax read print");
}

void *jkt_tensor_alloc(uint64_t byte_size) {
    void *ptr = malloc((size_t)byte_size);
    if (ptr == NULL) {
        jkt_runtime_error("runtime error: allocation Tensor impossible");
    }
    return ptr;
}

void jkt_tensor_free(void *ptr) {
    free(ptr);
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
