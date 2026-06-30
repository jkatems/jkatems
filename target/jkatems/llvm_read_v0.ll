; ModuleID = 'jkatems'
source_filename = "jkatems"

%jkatems.tensor.desc = type { ptr, ptr, ptr, ptr, i64, i64, i32, i32 }

declare void @jkt_print_bool(i8)
declare void @jkt_print_i64(i64)
declare void @jkt_print_u64(i64)
declare void @jkt_print_f64(double)
declare void @jkt_print_string(ptr)
declare ptr @jkt_tensor_alloc(i64)
declare void @jkt_tensor_free(ptr)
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

declare double @llvm.exp.f64(double)

@.jkatems.main.str.0 = private unnamed_addr constant [6 x i8] c"age: \00"
@.jkatems.main.str.1 = private unnamed_addr constant [8 x i8] c"score: \00"
@.jkatems.main.str.2 = private unnamed_addr constant [14 x i8] c"enabled 0/1: \00"
@.jkatems.main.str.3 = private unnamed_addr constant [7 x i8] c"name: \00"
define i32 @main() {
entry:
  %age.addr.0 = alloca i32
  %t0 = call i32 @jkt_read_i32(ptr @.jkatems.main.str.0)
  store i32 %t0, ptr %age.addr.0
  %score.addr.1 = alloca double
  %t1 = call double @jkt_read_f64(ptr @.jkatems.main.str.1)
  store double %t1, ptr %score.addr.1
  %enabled.addr.2 = alloca i1
  %t2 = call i8 @jkt_read_bool(ptr @.jkatems.main.str.2)
  %t3 = icmp ne i8 %t2, 0
  store i1 %t3, ptr %enabled.addr.2
  %name.addr.3 = alloca ptr
  %t4 = call ptr @jkt_read_string(ptr @.jkatems.main.str.3)
  store ptr %t4, ptr %name.addr.3
  %t5 = load i32, ptr %age.addr.0
  %t6 = sext i32 %t5 to i64
  call void @jkt_print_i64(i64 %t6)
  %t7 = load double, ptr %score.addr.1
  call void @jkt_print_f64(double %t7)
  %t8 = load i1, ptr %enabled.addr.2
  %t9 = zext i1 %t8 to i8
  call void @jkt_print_bool(i8 %t9)
  %t10 = load ptr, ptr %name.addr.3
  call void @jkt_print_string(ptr %t10)
  ret i32 0
}

