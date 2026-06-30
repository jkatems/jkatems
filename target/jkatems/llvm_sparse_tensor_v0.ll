; ModuleID = 'jkatems'
source_filename = "jkatems"

%jkatems.tensor.desc = type { ptr, ptr, ptr, ptr, i64, i64, i32, i32 }

declare ptr @jkt_runtime_version()
declare void @jkt_runtime_diagnostics()
declare void @jkt_print_bool(i8)
declare void @jkt_print_i64(i64)
declare void @jkt_print_u64(i64)
declare void @jkt_print_f64(double)
declare void @jkt_print_string(ptr)
declare ptr @jkt_tensor_alloc(i64)
declare void @jkt_tensor_free(ptr)
declare void @jkt_tensor_print(ptr)
declare void @jkt_tensor_matmul(ptr, ptr, ptr)
declare void @jkt_tensor_relu(ptr, ptr)
declare void @jkt_tensor_softmax(ptr, ptr)
declare i8 @jkt_read_i8(ptr)
declare i16 @jkt_read_i16(ptr)
declare i32 @jkt_read_i32(ptr)
declare i64 @jkt_read_i64(ptr)
declare i8 @jkt_read_u8(ptr)
declare i16 @jkt_read_u16(ptr)
declare i32 @jkt_read_u32(ptr)
declare i64 @jkt_read_u64(ptr)
declare float @jkt_read_f32(ptr)
declare double @jkt_read_f64(ptr)
declare i8 @jkt_read_bool(ptr)
declare ptr @jkt_read_string(ptr)

@.jkatems.main.tensor.shape.0 = private unnamed_addr constant [2 x i64] [i64 2, i64 2]
@.jkatems.main.tensor.strides.1 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.main.str.2 = private unnamed_addr constant [4 x i8] c"coo\00"
@.jkatems.main.tensor.shape.3 = private unnamed_addr constant [2 x i64] [i64 2, i64 2]
@.jkatems.main.tensor.strides.4 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.main.tensor.shape.5 = private unnamed_addr constant [2 x i64] [i64 2, i64 2]
@.jkatems.main.tensor.strides.6 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
define i32 @main() {
entry:
  %sparse.tensor.data.0 = call ptr @jkt_tensor_alloc(i64 16)
  %sparse.tensor.desc.0 = alloca %jkatems.tensor.desc
  %t0 = getelementptr inbounds %jkatems.tensor.desc, ptr %sparse.tensor.desc.0, i64 0, i32 0
  store ptr %sparse.tensor.data.0, ptr %t0
  %t1 = getelementptr inbounds %jkatems.tensor.desc, ptr %sparse.tensor.desc.0, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.0, ptr %t1
  %t2 = getelementptr inbounds %jkatems.tensor.desc, ptr %sparse.tensor.desc.0, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.1, ptr %t2
  %t3 = getelementptr inbounds %jkatems.tensor.desc, ptr %sparse.tensor.desc.0, i64 0, i32 3
  store ptr @.jkatems.main.str.2, ptr %t3
  %t4 = getelementptr inbounds %jkatems.tensor.desc, ptr %sparse.tensor.desc.0, i64 0, i32 4
  store i64 2, ptr %t4
  %t5 = getelementptr inbounds %jkatems.tensor.desc, ptr %sparse.tensor.desc.0, i64 0, i32 5
  store i64 4, ptr %t5
  %t6 = getelementptr inbounds %jkatems.tensor.desc, ptr %sparse.tensor.desc.0, i64 0, i32 6
  store i32 3, ptr %t6
  %t7 = getelementptr inbounds %jkatems.tensor.desc, ptr %sparse.tensor.desc.0, i64 0, i32 7
  store i32 1, ptr %t7
  %t8 = getelementptr inbounds %jkatems.tensor.desc, ptr %sparse.tensor.desc.0, i64 0, i32 0
  %t9 = load ptr, ptr %t8
  %t10 = getelementptr inbounds [4 x i32], ptr %t9, i64 0, i64 0
  store i32 1, ptr %t10
  %t11 = getelementptr inbounds %jkatems.tensor.desc, ptr %sparse.tensor.desc.0, i64 0, i32 0
  %t12 = load ptr, ptr %t11
  %t13 = getelementptr inbounds [4 x i32], ptr %t12, i64 0, i64 1
  store i32 0, ptr %t13
  %t14 = getelementptr inbounds %jkatems.tensor.desc, ptr %sparse.tensor.desc.0, i64 0, i32 0
  %t15 = load ptr, ptr %t14
  %t16 = getelementptr inbounds [4 x i32], ptr %t15, i64 0, i64 2
  store i32 0, ptr %t16
  %t17 = getelementptr inbounds %jkatems.tensor.desc, ptr %sparse.tensor.desc.0, i64 0, i32 0
  %t18 = load ptr, ptr %t17
  %t19 = getelementptr inbounds [4 x i32], ptr %t18, i64 0, i64 3
  store i32 2, ptr %t19
  %dense.tensor.data.1 = call ptr @jkt_tensor_alloc(i64 16)
  %dense.tensor.desc.1 = alloca %jkatems.tensor.desc
  %t20 = getelementptr inbounds %jkatems.tensor.desc, ptr %dense.tensor.desc.1, i64 0, i32 0
  store ptr %dense.tensor.data.1, ptr %t20
  %t21 = getelementptr inbounds %jkatems.tensor.desc, ptr %dense.tensor.desc.1, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.3, ptr %t21
  %t22 = getelementptr inbounds %jkatems.tensor.desc, ptr %dense.tensor.desc.1, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.4, ptr %t22
  %t23 = getelementptr inbounds %jkatems.tensor.desc, ptr %dense.tensor.desc.1, i64 0, i32 3
  store ptr null, ptr %t23
  %t24 = getelementptr inbounds %jkatems.tensor.desc, ptr %dense.tensor.desc.1, i64 0, i32 4
  store i64 2, ptr %t24
  %t25 = getelementptr inbounds %jkatems.tensor.desc, ptr %dense.tensor.desc.1, i64 0, i32 5
  store i64 4, ptr %t25
  %t26 = getelementptr inbounds %jkatems.tensor.desc, ptr %dense.tensor.desc.1, i64 0, i32 6
  store i32 3, ptr %t26
  %t27 = getelementptr inbounds %jkatems.tensor.desc, ptr %dense.tensor.desc.1, i64 0, i32 7
  store i32 0, ptr %t27
  %t28 = getelementptr inbounds %jkatems.tensor.desc, ptr %dense.tensor.desc.1, i64 0, i32 0
  %t29 = load ptr, ptr %t28
  %t30 = getelementptr inbounds [4 x i32], ptr %t29, i64 0, i64 0
  store i32 3, ptr %t30
  %t31 = getelementptr inbounds %jkatems.tensor.desc, ptr %dense.tensor.desc.1, i64 0, i32 0
  %t32 = load ptr, ptr %t31
  %t33 = getelementptr inbounds [4 x i32], ptr %t32, i64 0, i64 1
  store i32 4, ptr %t33
  %t34 = getelementptr inbounds %jkatems.tensor.desc, ptr %dense.tensor.desc.1, i64 0, i32 0
  %t35 = load ptr, ptr %t34
  %t36 = getelementptr inbounds [4 x i32], ptr %t35, i64 0, i64 2
  store i32 5, ptr %t36
  %t37 = getelementptr inbounds %jkatems.tensor.desc, ptr %dense.tensor.desc.1, i64 0, i32 0
  %t38 = load ptr, ptr %t37
  %t39 = getelementptr inbounds [4 x i32], ptr %t38, i64 0, i64 3
  store i32 6, ptr %t39
  %product.tensor.data.2 = call ptr @jkt_tensor_alloc(i64 16)
  %product.tensor.desc.2 = alloca %jkatems.tensor.desc
  %t40 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 0
  store ptr %product.tensor.data.2, ptr %t40
  %t41 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.5, ptr %t41
  %t42 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.6, ptr %t42
  %t43 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 3
  store ptr null, ptr %t43
  %t44 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 4
  store i64 2, ptr %t44
  %t45 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 5
  store i64 4, ptr %t45
  %t46 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 6
  store i32 3, ptr %t46
  %t47 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 7
  store i32 0, ptr %t47
  call void @jkt_tensor_matmul(ptr %product.tensor.desc.2, ptr %sparse.tensor.desc.0, ptr %dense.tensor.desc.1)
  call void @jkt_tensor_print(ptr %sparse.tensor.desc.0)
  call void @jkt_tensor_print(ptr %product.tensor.desc.2)
  %t48 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 0
  %t49 = load ptr, ptr %t48
  call void @jkt_tensor_free(ptr %t49)
  %t50 = getelementptr inbounds %jkatems.tensor.desc, ptr %dense.tensor.desc.1, i64 0, i32 0
  %t51 = load ptr, ptr %t50
  call void @jkt_tensor_free(ptr %t51)
  %t52 = getelementptr inbounds %jkatems.tensor.desc, ptr %sparse.tensor.desc.0, i64 0, i32 0
  %t53 = load ptr, ptr %t52
  call void @jkt_tensor_free(ptr %t53)
  ret i32 0
}

