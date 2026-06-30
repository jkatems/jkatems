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

define i32 @main() {
entry:
  %total.addr.0 = alloca i32
  store i32 0, ptr %total.addr.0
  %one.addr.1 = alloca i32
  store i32 1, ptr %one.addr.1
  %skip.addr.2 = alloca i32
  store i32 2, ptr %skip.addr.2
  %stop.addr.3 = alloca i32
  store i32 5, ptr %stop.addr.3
  %limit.addr.4 = alloca i32
  store i32 8, ptr %limit.addr.4
  %i.addr.5 = alloca i32
  store i32 0, ptr %i.addr.5
  br label %for.cond.0
for.cond.0:
  %t0 = load i32, ptr %i.addr.5
  %t1 = load i32, ptr %limit.addr.4
  %t2 = icmp slt i32 %t0, %t1
  br i1 %t2, label %for.body.1, label %for.end.3
for.body.1:
  %t3 = load i32, ptr %i.addr.5
  %t4 = load i32, ptr %skip.addr.2
  %t5 = icmp eq i32 %t3, %t4
  br i1 %t5, label %if.then.4, label %if.else.5
if.then.4:
  br label %for.update.2
if.else.5:
  br label %if.end.6
if.end.6:
  %t6 = load i32, ptr %i.addr.5
  %t7 = load i32, ptr %stop.addr.3
  %t8 = icmp eq i32 %t6, %t7
  br i1 %t8, label %if.then.7, label %if.else.8
if.then.7:
  br label %for.end.3
if.else.8:
  br label %if.end.9
if.end.9:
  %t9 = load i32, ptr %total.addr.0
  %t10 = load i32, ptr %i.addr.5
  %t11 = add i32 %t9, %t10
  store i32 %t11, ptr %total.addr.0
  br label %for.update.2
for.update.2:
  %t12 = load i32, ptr %i.addr.5
  %t13 = load i32, ptr %one.addr.1
  %t14 = add i32 %t12, %t13
  store i32 %t14, ptr %i.addr.5
  br label %for.cond.0
for.end.3:
  %t15 = load i32, ptr %total.addr.0
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t15)
  ret i32 0
}

