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

@.jkatems.Tiny.forward.tensor.shape.0 = private unnamed_addr constant [2 x i64] [i64 2, i64 2]
@.jkatems.Tiny.forward.tensor.strides.1 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.Tiny.forward.tensor.shape.2 = private unnamed_addr constant [2 x i64] [i64 1, i64 2]
@.jkatems.Tiny.forward.tensor.strides.3 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
define void @Tiny.forward(ptr %__jkatems.ret, ptr %x) {
entry:
  %weights.tensor.data.0 = call ptr @jkt_tensor_alloc(i64 16)
  %weights.tensor.desc.0 = alloca %jkatems.tensor.desc
  %t0 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  store ptr %weights.tensor.data.0, ptr %t0
  %t1 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 1
  store ptr @.jkatems.Tiny.forward.tensor.shape.0, ptr %t1
  %t2 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 2
  store ptr @.jkatems.Tiny.forward.tensor.strides.1, ptr %t2
  %t3 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 3
  store ptr null, ptr %t3
  %t4 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 4
  store i64 2, ptr %t4
  %t5 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 5
  store i64 4, ptr %t5
  %t6 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 6
  store i32 3, ptr %t6
  %t7 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 7
  store i32 0, ptr %t7
  %t8 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  %t9 = load ptr, ptr %t8
  %t10 = getelementptr inbounds [4 x i32], ptr %t9, i64 0, i64 0
  store i32 1, ptr %t10
  %t11 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  %t12 = load ptr, ptr %t11
  %t13 = getelementptr inbounds [4 x i32], ptr %t12, i64 0, i64 1
  store i32 2, ptr %t13
  %t14 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  %t15 = load ptr, ptr %t14
  %t16 = getelementptr inbounds [4 x i32], ptr %t15, i64 0, i64 2
  store i32 3, ptr %t16
  %t17 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  %t18 = load ptr, ptr %t17
  %t19 = getelementptr inbounds [4 x i32], ptr %t18, i64 0, i64 3
  store i32 4, ptr %t19
  %tmp.tensor.data.1 = call ptr @jkt_tensor_alloc(i64 8)
  %tmp.tensor.desc.1 = alloca %jkatems.tensor.desc
  %t20 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 0
  store ptr %tmp.tensor.data.1, ptr %t20
  %t21 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 1
  store ptr @.jkatems.Tiny.forward.tensor.shape.2, ptr %t21
  %t22 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 2
  store ptr @.jkatems.Tiny.forward.tensor.strides.3, ptr %t22
  %t23 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 3
  store ptr null, ptr %t23
  %t24 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 4
  store i64 2, ptr %t24
  %t25 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 5
  store i64 2, ptr %t25
  %t26 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 6
  store i32 3, ptr %t26
  %t27 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 7
  store i32 0, ptr %t27
  call void @jkt_tensor_matmul(ptr %tmp.tensor.desc.1, ptr %x, ptr %weights.tensor.desc.0)
  %t28 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 0
  %t29 = load ptr, ptr %t28
  %t30 = getelementptr inbounds [2 x i32], ptr %t29, i64 0, i64 0
  %t31 = load i32, ptr %t30
  %t32 = getelementptr inbounds %jkatems.tensor.desc, ptr %__jkatems.ret, i64 0, i32 0
  %t33 = load ptr, ptr %t32
  %t34 = getelementptr inbounds [2 x i32], ptr %t33, i64 0, i64 0
  store i32 %t31, ptr %t34
  %t35 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 0
  %t36 = load ptr, ptr %t35
  %t37 = getelementptr inbounds [2 x i32], ptr %t36, i64 0, i64 1
  %t38 = load i32, ptr %t37
  %t39 = getelementptr inbounds %jkatems.tensor.desc, ptr %__jkatems.ret, i64 0, i32 0
  %t40 = load ptr, ptr %t39
  %t41 = getelementptr inbounds [2 x i32], ptr %t40, i64 0, i64 1
  store i32 %t38, ptr %t41
  %t42 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 0
  %t43 = load ptr, ptr %t42
  call void @jkt_tensor_free(ptr %t43)
  %t44 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  %t45 = load ptr, ptr %t44
  call void @jkt_tensor_free(ptr %t45)
  ret void
}

@.jkatems.main.tensor.shape.0 = private unnamed_addr constant [2 x i64] [i64 1, i64 2]
@.jkatems.main.tensor.strides.1 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.main.tensor.shape.2 = private unnamed_addr constant [2 x i64] [i64 1, i64 2]
@.jkatems.main.tensor.strides.3 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
define i32 @main() {
entry:
  %input.tensor.data.0 = call ptr @jkt_tensor_alloc(i64 8)
  %input.tensor.desc.0 = alloca %jkatems.tensor.desc
  %t0 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 0
  store ptr %input.tensor.data.0, ptr %t0
  %t1 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.0, ptr %t1
  %t2 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.1, ptr %t2
  %t3 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 3
  store ptr null, ptr %t3
  %t4 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 4
  store i64 2, ptr %t4
  %t5 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 5
  store i64 2, ptr %t5
  %t6 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 6
  store i32 3, ptr %t6
  %t7 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 7
  store i32 0, ptr %t7
  %t8 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 0
  %t9 = load ptr, ptr %t8
  %t10 = getelementptr inbounds [2 x i32], ptr %t9, i64 0, i64 0
  store i32 5, ptr %t10
  %t11 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 0
  %t12 = load ptr, ptr %t11
  %t13 = getelementptr inbounds [2 x i32], ptr %t12, i64 0, i64 1
  store i32 6, ptr %t13
  %output.tensor.data.1 = call ptr @jkt_tensor_alloc(i64 8)
  %output.tensor.desc.1 = alloca %jkatems.tensor.desc
  %t14 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 0
  store ptr %output.tensor.data.1, ptr %t14
  %t15 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.2, ptr %t15
  %t16 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.3, ptr %t16
  %t17 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 3
  store ptr null, ptr %t17
  %t18 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 4
  store i64 2, ptr %t18
  %t19 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 5
  store i64 2, ptr %t19
  %t20 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 6
  store i32 3, ptr %t20
  %t21 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 7
  store i32 0, ptr %t21
  call void @Tiny.forward(ptr %output.tensor.desc.1, ptr %input.tensor.desc.0)
  call void @jkt_tensor_print(ptr %output.tensor.desc.1)
  %t22 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 0
  %t23 = load ptr, ptr %t22
  call void @jkt_tensor_free(ptr %t23)
  %t24 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 0
  %t25 = load ptr, ptr %t24
  call void @jkt_tensor_free(ptr %t25)
  ret i32 0
}

