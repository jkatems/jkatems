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

declare double @llvm.exp.f64(double)

define void @passthrough(ptr %__jkatems.ret, ptr %x) {
entry:
  %t0 = getelementptr inbounds %jkatems.tensor.desc, ptr %x, i64 0, i32 0
  %t1 = load ptr, ptr %t0
  %t2 = getelementptr inbounds [4 x i32], ptr %t1, i64 0, i64 0
  %t3 = load i32, ptr %t2
  %t4 = getelementptr inbounds %jkatems.tensor.desc, ptr %__jkatems.ret, i64 0, i32 0
  %t5 = load ptr, ptr %t4
  %t6 = getelementptr inbounds [4 x i32], ptr %t5, i64 0, i64 0
  store i32 %t3, ptr %t6
  %t7 = getelementptr inbounds %jkatems.tensor.desc, ptr %x, i64 0, i32 0
  %t8 = load ptr, ptr %t7
  %t9 = getelementptr inbounds [4 x i32], ptr %t8, i64 0, i64 1
  %t10 = load i32, ptr %t9
  %t11 = getelementptr inbounds %jkatems.tensor.desc, ptr %__jkatems.ret, i64 0, i32 0
  %t12 = load ptr, ptr %t11
  %t13 = getelementptr inbounds [4 x i32], ptr %t12, i64 0, i64 1
  store i32 %t10, ptr %t13
  %t14 = getelementptr inbounds %jkatems.tensor.desc, ptr %x, i64 0, i32 0
  %t15 = load ptr, ptr %t14
  %t16 = getelementptr inbounds [4 x i32], ptr %t15, i64 0, i64 2
  %t17 = load i32, ptr %t16
  %t18 = getelementptr inbounds %jkatems.tensor.desc, ptr %__jkatems.ret, i64 0, i32 0
  %t19 = load ptr, ptr %t18
  %t20 = getelementptr inbounds [4 x i32], ptr %t19, i64 0, i64 2
  store i32 %t17, ptr %t20
  %t21 = getelementptr inbounds %jkatems.tensor.desc, ptr %x, i64 0, i32 0
  %t22 = load ptr, ptr %t21
  %t23 = getelementptr inbounds [4 x i32], ptr %t22, i64 0, i64 3
  %t24 = load i32, ptr %t23
  %t25 = getelementptr inbounds %jkatems.tensor.desc, ptr %__jkatems.ret, i64 0, i32 0
  %t26 = load ptr, ptr %t25
  %t27 = getelementptr inbounds [4 x i32], ptr %t26, i64 0, i64 3
  store i32 %t24, ptr %t27
  ret void
}

@.jkatems.main.tensor.shape.0 = private unnamed_addr constant [2 x i64] [i64 2, i64 2]
@.jkatems.main.tensor.strides.1 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.main.tensor.shape.2 = private unnamed_addr constant [2 x i64] [i64 2, i64 2]
@.jkatems.main.tensor.strides.3 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.main.str.4 = private unnamed_addr constant [28 x i8] c"Tensor<Int32, shape=[2, 2]>\00"
define i32 @main() {
entry:
  %values.tensor.data.0 = alloca [4 x i32]
  %values.tensor.desc.0 = alloca %jkatems.tensor.desc
  %t0 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 0
  store ptr %values.tensor.data.0, ptr %t0
  %t1 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.0, ptr %t1
  %t2 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.1, ptr %t2
  %t3 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 3
  store ptr null, ptr %t3
  %t4 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 4
  store i64 2, ptr %t4
  %t5 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 5
  store i64 4, ptr %t5
  %t6 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 6
  store i32 3, ptr %t6
  %t7 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 7
  store i32 0, ptr %t7
  %t8 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 0
  %t9 = load ptr, ptr %t8
  %t10 = getelementptr inbounds [4 x i32], ptr %t9, i64 0, i64 0
  store i32 1, ptr %t10
  %t11 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 0
  %t12 = load ptr, ptr %t11
  %t13 = getelementptr inbounds [4 x i32], ptr %t12, i64 0, i64 1
  store i32 2, ptr %t13
  %t14 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 0
  %t15 = load ptr, ptr %t14
  %t16 = getelementptr inbounds [4 x i32], ptr %t15, i64 0, i64 2
  store i32 3, ptr %t16
  %t17 = getelementptr inbounds %jkatems.tensor.desc, ptr %values.tensor.desc.0, i64 0, i32 0
  %t18 = load ptr, ptr %t17
  %t19 = getelementptr inbounds [4 x i32], ptr %t18, i64 0, i64 3
  store i32 4, ptr %t19
  %copied.tensor.data.1 = alloca [4 x i32]
  %copied.tensor.desc.1 = alloca %jkatems.tensor.desc
  %t20 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 0
  store ptr %copied.tensor.data.1, ptr %t20
  %t21 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.2, ptr %t21
  %t22 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.3, ptr %t22
  %t23 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 3
  store ptr null, ptr %t23
  %t24 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 4
  store i64 2, ptr %t24
  %t25 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 5
  store i64 4, ptr %t25
  %t26 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 6
  store i32 3, ptr %t26
  %t27 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 7
  store i32 0, ptr %t27
  call void @passthrough(ptr %copied.tensor.desc.1, ptr %values.tensor.desc.0)
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.string, ptr @.jkatems.main.str.4)
  %t28 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 0
  %t29 = load ptr, ptr %t28
  %t30 = getelementptr inbounds [4 x i32], ptr %t29, i64 0, i64 0
  %t31 = load i32, ptr %t30
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t31)
  %t32 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 0
  %t33 = load ptr, ptr %t32
  %t34 = getelementptr inbounds [4 x i32], ptr %t33, i64 0, i64 1
  %t35 = load i32, ptr %t34
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t35)
  %t36 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 0
  %t37 = load ptr, ptr %t36
  %t38 = getelementptr inbounds [4 x i32], ptr %t37, i64 0, i64 2
  %t39 = load i32, ptr %t38
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t39)
  %t40 = getelementptr inbounds %jkatems.tensor.desc, ptr %copied.tensor.desc.1, i64 0, i32 0
  %t41 = load ptr, ptr %t40
  %t42 = getelementptr inbounds [4 x i32], ptr %t41, i64 0, i64 3
  %t43 = load i32, ptr %t42
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t43)
  ret i32 0
}

