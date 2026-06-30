; ModuleID = 'jkatems'
source_filename = "jkatems"

@.jkatems.print.i32 = private unnamed_addr constant [4 x i8] c"%d\0A\00"

@.jkatems.print.i64 = private unnamed_addr constant [6 x i8] c"%lld\0A\00"
@.jkatems.print.u32 = private unnamed_addr constant [4 x i8] c"%u\0A\00"
@.jkatems.print.u64 = private unnamed_addr constant [6 x i8] c"%llu\0A\00"
@.jkatems.print.f64 = private unnamed_addr constant [4 x i8] c"%f\0A\00"
@.jkatems.print.bool = private unnamed_addr constant [4 x i8] c"%s\0A\00"
@.jkatems.print.string = private unnamed_addr constant [4 x i8] c"%s\0A\00"
@.jkatems.bool.true = private unnamed_addr constant [5 x i8] c"true\00"
@.jkatems.bool.false = private unnamed_addr constant [6 x i8] c"false\00"

declare i32 @printf(ptr, ...)

@.jkatems.main.str.0 = private unnamed_addr constant [12 x i8] c"tensor demo\00"
@.jkatems.main.str.1 = private unnamed_addr constant [28 x i8] c"Tensor<Int32, shape=[2, 2]>\00"
define i32 @main() {
entry:
  %title.addr.0 = alloca ptr
  store ptr @.jkatems.main.str.0, ptr %title.addr.0
  %values.tensor.1 = alloca [4 x i32]
  %t0 = getelementptr inbounds [4 x i32], ptr %values.tensor.1, i64 0, i64 0
  store i32 1, ptr %t0
  %t1 = getelementptr inbounds [4 x i32], ptr %values.tensor.1, i64 0, i64 1
  store i32 2, ptr %t1
  %t2 = getelementptr inbounds [4 x i32], ptr %values.tensor.1, i64 0, i64 2
  store i32 3, ptr %t2
  %t3 = getelementptr inbounds [4 x i32], ptr %values.tensor.1, i64 0, i64 3
  store i32 4, ptr %t3
  %t4 = load ptr, ptr %title.addr.0
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.string, ptr %t4)
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.string, ptr @.jkatems.main.str.1)
  %t5 = getelementptr inbounds [4 x i32], ptr %values.tensor.1, i64 0, i64 0
  %t6 = load i32, ptr %t5
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t6)
  %t7 = getelementptr inbounds [4 x i32], ptr %values.tensor.1, i64 0, i64 1
  %t8 = load i32, ptr %t7
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t8)
  %t9 = getelementptr inbounds [4 x i32], ptr %values.tensor.1, i64 0, i64 2
  %t10 = load i32, ptr %t9
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t10)
  %t11 = getelementptr inbounds [4 x i32], ptr %values.tensor.1, i64 0, i64 3
  %t12 = load i32, ptr %t11
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t12)
  ret i32 0
}

