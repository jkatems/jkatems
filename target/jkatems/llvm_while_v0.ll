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

define i32 @sum_to(i32 %limit) {
entry:
  %limit.addr.0 = alloca i32
  store i32 %limit, ptr %limit.addr.0
  %i.addr.1 = alloca i32
  store i32 0, ptr %i.addr.1
  %one.addr.2 = alloca i32
  store i32 1, ptr %one.addr.2
  %total.addr.3 = alloca i32
  store i32 0, ptr %total.addr.3
  br label %while.cond.0
while.cond.0:
  %t0 = load i32, ptr %i.addr.1
  %t1 = load i32, ptr %limit.addr.0
  %t2 = icmp slt i32 %t0, %t1
  br i1 %t2, label %while.body.1, label %while.end.2
while.body.1:
  %t3 = load i32, ptr %total.addr.3
  %t4 = load i32, ptr %i.addr.1
  %t5 = add i32 %t3, %t4
  store i32 %t5, ptr %total.addr.3
  %t6 = load i32, ptr %i.addr.1
  %t7 = load i32, ptr %one.addr.2
  %t8 = add i32 %t6, %t7
  store i32 %t8, ptr %i.addr.1
  br label %while.cond.0
while.end.2:
  %t9 = load i32, ptr %total.addr.3
  ret i32 %t9
}

define i32 @main() {
entry:
  %limit.addr.0 = alloca i32
  store i32 5, ptr %limit.addr.0
  %result.addr.1 = alloca i32
  %t0 = load i32, ptr %limit.addr.0
  %t1 = call i32 @sum_to(i32 %t0)
  store i32 %t1, ptr %result.addr.1
  %t2 = load i32, ptr %result.addr.1
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t2)
  ret i32 0
}

