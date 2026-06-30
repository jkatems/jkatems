; ModuleID = 'jkatems'
source_filename = "jkatems"

%jkatems.tensor.desc = type { ptr, ptr, ptr, ptr, i64, i64, i32, i32 }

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

declare ptr @malloc(i64)
declare void @free(ptr)

declare double @llvm.exp.f64(double)

define void @main() {
entry:
  %a.addr.0 = alloca i32
  store i32 45, ptr %a.addr.0
  %b.addr.1 = alloca i32
  store i32 87, ptr %b.addr.1
  %t0 = load i32, ptr %a.addr.0
  %t1 = load i32, ptr %b.addr.1
  %t2 = add i32 %t0, %t1
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t2)
  ret void
}

