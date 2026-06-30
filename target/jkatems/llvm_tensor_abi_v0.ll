; ModuleID = 'jkatems'
source_filename = "jkatems"

%jkatems.tensor.desc = type { ptr, ptr, ptr, ptr, i64, i64, i32, i32 }

declare ptr @jkt_runtime_version()
declare void @jkt_runtime_diagnostics()
declare ptr @jkt_arena_create()
declare void @jkt_arena_reset(ptr)
declare void @jkt_arena_destroy(ptr)
declare void @jkt_print_bool(i8)
declare void @jkt_print_i64(i64)
declare void @jkt_print_u64(i64)
declare void @jkt_print_f64(double)
declare void @jkt_print_string(ptr)
declare ptr @jkt_tensor_alloc(i64)
declare ptr @jkt_tensor_alloc_in_arena(ptr, i64)
declare void @jkt_tensor_free(ptr)
declare void @jkt_tensor_retain(ptr)
declare void @jkt_tensor_release(ptr)
declare i64 @jkt_tensor_ref_count(ptr)
declare i64 @jkt_tensor_live_allocations()
declare i64 @jkt_tensor_live_bytes()
declare i64 @jkt_tensor_total_allocation_count()
declare i64 @jkt_tensor_total_free_count()
declare void @jkt_tensor_copy(ptr, ptr)
declare void @jkt_tensor_assign(ptr, ptr)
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

define void @passthrough(ptr %__jkatems.ret, ptr %x) {
entry:
  %__jkatems.arena = call ptr @jkt_arena_create()
  call void @jkt_tensor_copy(ptr %__jkatems.ret, ptr %x)
  call void @jkt_arena_destroy(ptr %__jkatems.arena)
  ret void
}

@.jkatems.main.tensor.shape.0 = private unnamed_addr constant [2 x i64] [i64 2, i64 2]
@.jkatems.main.tensor.strides.1 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.main.tensor.shape.2 = private unnamed_addr constant [2 x i64] [i64 2, i64 2]
@.jkatems.main.tensor.strides.3 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
define i32 @main() {
entry:
  %__jkatems.arena = call ptr @jkt_arena_create()
  %values.tensor.data.0 = call ptr @jkt_tensor_alloc_in_arena(ptr %__jkatems.arena, i64 16)
  %values.tensor.desc.0 = alloca %jkatems.tensor.desc
  %t0 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 0
  store ptr %values.tensor.data.0, ptr %t0
  %t1 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.0, ptr %t1
  %t2 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.1, ptr %t2
  %t3 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 3
  store ptr null, ptr %t3
  %t4 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 4
  store i64 2, ptr %t4
  %t5 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 5
  store i64 4, ptr %t5
  %t6 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 6
  store i32 3, ptr %t6
  %t7 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 7
  store i32 0, ptr %t7
  %t8 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 0
  %t9 = load ptr, ptr %t8
  %t10 = getelementptr inbounds [4 x i32], ptr %t9, i64 0, i64 0
  store i32 1, ptr %t10
  %t11 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 0
  %t12 = load ptr, ptr %t11
  %t13 = getelementptr inbounds [4 x i32], ptr %t12, i64 0, i64 1
  store i32 2, ptr %t13
  %t14 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 0
  %t15 = load ptr, ptr %t14
  %t16 = getelementptr inbounds [4 x i32], ptr %t15, i64 0, i64 2
  store i32 3, ptr %t16
  %t17 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 0
  %t18 = load ptr, ptr %t17
  %t19 = getelementptr inbounds [4 x i32], ptr %t18, i64 0, i64 3
  store i32 4, ptr %t19
  %copied.tensor.data.1 = call ptr @jkt_tensor_alloc_in_arena(ptr %__jkatems.arena, i64 16)
  %copied.tensor.desc.1 = alloca %jkatems.tensor.desc
  %t20 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 0
  store ptr %copied.tensor.data.1, ptr %t20
  %t21 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.2, ptr %t21
  %t22 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.3, ptr %t22
  %t23 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 3
  store ptr null, ptr %t23
  %t24 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 4
  store i64 2, ptr %t24
  %t25 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 5
  store i64 4, ptr %t25
  %t26 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 6
  store i32 3, ptr %t26
  %t27 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 7
  store i32 0, ptr %t27
  call void @passthrough(ptr %copied.tensor.desc.1, ptr %values.tensor.desc.0)
  call void @jkt_tensor_print(ptr %copied.tensor.desc.1)
  call void @jkt_tensor_release(ptr %copied.tensor.desc.1)
  call void @jkt_tensor_release(ptr %values.tensor.desc.0)
  call void @jkt_arena_destroy(ptr %__jkatems.arena)
  ret i32 0
}

