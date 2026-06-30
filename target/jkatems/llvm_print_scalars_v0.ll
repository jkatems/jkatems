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

define i32 @main() {
entry:
  %count.addr.0 = alloca i32
  store i32 42, ptr %count.addr.0
  %ok.addr.1 = alloca i1
  store i1 1, ptr %ok.addr.1
  %not_ok.addr.2 = alloca i1
  store i1 0, ptr %not_ok.addr.2
  %ratio.addr.3 = alloca double
  store double 3.5, ptr %ratio.addr.3
  %small.addr.4 = alloca float
  store float 1.25, ptr %small.addr.4
  %t0 = load i32, ptr %count.addr.0
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t0)
  %t1 = load i1, ptr %ok.addr.1
  %t2 = select i1 %t1, ptr @.jkatems.bool.true, ptr @.jkatems.bool.false
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.bool, ptr %t2)
  %t3 = load i1, ptr %not_ok.addr.2
  %t4 = select i1 %t3, ptr @.jkatems.bool.true, ptr @.jkatems.bool.false
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.bool, ptr %t4)
  %t5 = load double, ptr %ratio.addr.3
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.f64, double %t5)
  %t6 = load float, ptr %small.addr.4
  %t7 = fpext float %t6 to double
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.f64, double %t7)
  ret i32 0
}

