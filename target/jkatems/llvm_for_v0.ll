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
  %total.addr.0 = alloca i32
  store i32 0, ptr %total.addr.0
  %one.addr.1 = alloca i32
  store i32 1, ptr %one.addr.1
  %i.addr.2 = alloca i32
  store i32 0, ptr %i.addr.2
  br label %for.cond.0
for.cond.0:
  %t0 = load i32, ptr %i.addr.2
  %t1 = icmp slt i32 %t0, 5
  br i1 %t1, label %for.body.1, label %for.end.3
for.body.1:
  %t2 = load i32, ptr %total.addr.0
  %t3 = load i32, ptr %i.addr.2
  %t4 = add i32 %t2, %t3
  store i32 %t4, ptr %total.addr.0
  br label %for.update.2
for.update.2:
  %t5 = load i32, ptr %i.addr.2
  %t6 = load i32, ptr %one.addr.1
  %t7 = add i32 %t5, %t6
  store i32 %t7, ptr %i.addr.2
  br label %for.cond.0
for.end.3:
  %t8 = load i32, ptr %total.addr.0
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t8)
  ret i32 0
}

