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

define i32 @choose(i32 %value) {
entry:
  %value.addr.0 = alloca i32
  store i32 %value, ptr %value.addr.0
  %result.addr.1 = alloca i32
  store i32 0, ptr %result.addr.1
  %offset.addr.2 = alloca i32
  store i32 35, ptr %offset.addr.2
  %t0 = load i32, ptr %value.addr.0
  %t1 = icmp sgt i32 %t0, 40
  br i1 %t1, label %if.then.0, label %if.else.1
if.then.0:
  store i32 7, ptr %result.addr.1
  br label %if.end.2
if.else.1:
  store i32 3, ptr %result.addr.1
  br label %if.end.2
if.end.2:
  %t2 = load i32, ptr %result.addr.1
  %t3 = load i32, ptr %offset.addr.2
  %t4 = add i32 %t2, %t3
  ret i32 %t4
}

define i32 @max(i32 %a, i32 %b) {
entry:
  %a.addr.0 = alloca i32
  store i32 %a, ptr %a.addr.0
  %b.addr.1 = alloca i32
  store i32 %b, ptr %b.addr.1
  %t0 = load i32, ptr %a.addr.0
  %t1 = load i32, ptr %b.addr.1
  %t2 = icmp sgt i32 %t0, %t1
  br i1 %t2, label %if.then.0, label %if.else.1
if.then.0:
  %t3 = load i32, ptr %a.addr.0
  ret i32 %t3
if.else.1:
  %t4 = load i32, ptr %b.addr.1
  ret i32 %t4
}

define i32 @main() {
entry:
  %t0 = call i32 @choose(i32 50)
  %t1 = call i32 @max(i32 %t0, i32 1)
  ret i32 %t1
}

