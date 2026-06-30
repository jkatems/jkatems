; ModuleID = 'jkatems'
source_filename = "jkatems"

@.jkatems.print.i32 = private unnamed_addr constant [4 x i8] c"%d\0A\00"

declare i32 @printf(ptr, ...)

define i32 @add(i32 %a, i32 %b) {
entry:
  %a.addr.0 = alloca i32
  store i32 %a, ptr %a.addr.0
  %b.addr.1 = alloca i32
  store i32 %b, ptr %b.addr.1
  %result.addr.2 = alloca i32
  %t0 = load i32, ptr %a.addr.0
  %t1 = load i32, ptr %b.addr.1
  %t2 = add i32 %t0, %t1
  store i32 %t2, ptr %result.addr.2
  %t3 = load i32, ptr %result.addr.2
  ret i32 %t3
}

define i32 @score(i32 %base, i32 %bonus) {
entry:
  %base.addr.0 = alloca i32
  store i32 %base, ptr %base.addr.0
  %bonus.addr.1 = alloca i32
  store i32 %bonus, ptr %bonus.addr.1
  %two.addr.2 = alloca i32
  store i32 2, ptr %two.addr.2
  %doubled.addr.3 = alloca i32
  %t0 = load i32, ptr %bonus.addr.1
  %t1 = load i32, ptr %two.addr.2
  %t2 = mul i32 %t0, %t1
  store i32 %t2, ptr %doubled.addr.3
  %t3 = load i32, ptr %base.addr.0
  %t4 = load i32, ptr %doubled.addr.3
  %t5 = call i32 @add(i32 %t3, i32 %t4)
  ret i32 %t5
}

define i32 @main() {
entry:
  %t0 = call i32 @score(i32 40, i32 1)
  ret i32 %t0
}

