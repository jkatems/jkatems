; ModuleID = 'jkatems'
source_filename = "jkatems"

@.jkatems.print.i32 = private unnamed_addr constant [4 x i8] c"%d\0A\00"

@.jkatems.print.i64 = private unnamed_addr constant [6 x i8] c"%lld\0A\00"
@.jkatems.print.u32 = private unnamed_addr constant [4 x i8] c"%u\0A\00"
@.jkatems.print.u64 = private unnamed_addr constant [6 x i8] c"%llu\0A\00"
@.jkatems.print.f64 = private unnamed_addr constant [4 x i8] c"%f\0A\00"
@.jkatems.print.bool = private unnamed_addr constant [4 x i8] c"%s\0A\00"
@.jkatems.bool.true = private unnamed_addr constant [5 x i8] c"true\00"
@.jkatems.bool.false = private unnamed_addr constant [6 x i8] c"false\00"

declare i32 @printf(ptr, ...)

define i32 @answer() {
entry:
  %base.addr.0 = alloca i32
  store i32 40, ptr %base.addr.0
  %bonus.addr.1 = alloca i32
  store i32 2, ptr %bonus.addr.1
  %t0 = load i32, ptr %base.addr.0
  %t1 = load i32, ptr %bonus.addr.1
  %t2 = add i32 %t0, %t1
  ret i32 %t2
}

define i32 @main() {
entry:
  %value.addr.0 = alloca i32
  %t0 = call i32 @answer()
  store i32 %t0, ptr %value.addr.0
  %t1 = load i32, ptr %value.addr.0
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t1)
  ret i32 0
}

