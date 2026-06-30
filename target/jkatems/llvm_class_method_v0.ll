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

@.jkatems.Linear.apply.tensor.shape.0 = private unnamed_addr constant [2 x i64] [i64 2, i64 2]
@.jkatems.Linear.apply.tensor.strides.1 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.Linear.apply.tensor.shape.2 = private unnamed_addr constant [2 x i64] [i64 1, i64 2]
@.jkatems.Linear.apply.tensor.strides.3 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
define void @Linear.apply(ptr %__jkatems.ret, ptr %x) {
entry:
  %weights.tensor.data.0 = call ptr @malloc(i64 16)
  %weights.tensor.desc.0 = alloca %jkatems.tensor.desc
  %t0 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  store ptr %weights.tensor.data.0, ptr %t0
  %t1 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 1
  store ptr @.jkatems.Linear.apply.tensor.shape.0, ptr %t1
  %t2 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 2
  store ptr @.jkatems.Linear.apply.tensor.strides.1, ptr %t2
  %t3 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 3
  store ptr null, ptr %t3
  %t4 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 4
  store i64 2, ptr %t4
  %t5 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 5
  store i64 4, ptr %t5
  %t6 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 6
  store i32 3, ptr %t6
  %t7 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 7
  store i32 0, ptr %t7
  %t8 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  %t9 = load ptr, ptr %t8
  %t10 = getelementptr inbounds [4 x i32], ptr %t9, i64 0, i64 0
  store i32 2, ptr %t10
  %t11 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  %t12 = load ptr, ptr %t11
  %t13 = getelementptr inbounds [4 x i32], ptr %t12, i64 0, i64 1
  store i32 0, ptr %t13
  %t14 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  %t15 = load ptr, ptr %t14
  %t16 = getelementptr inbounds [4 x i32], ptr %t15, i64 0, i64 2
  store i32 0, ptr %t16
  %t17 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  %t18 = load ptr, ptr %t17
  %t19 = getelementptr inbounds [4 x i32], ptr %t18, i64 0, i64 3
  store i32 3, ptr %t19
  %tmp.tensor.data.1 = call ptr @malloc(i64 8)
  %tmp.tensor.desc.1 = alloca %jkatems.tensor.desc
  %t20 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 0
  store ptr %tmp.tensor.data.1, ptr %t20
  %t21 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 1
  store ptr @.jkatems.Linear.apply.tensor.shape.2, ptr %t21
  %t22 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 2
  store ptr @.jkatems.Linear.apply.tensor.strides.3, ptr %t22
  %t23 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 3
  store ptr null, ptr %t23
  %t24 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 4
  store i64 2, ptr %t24
  %t25 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 5
  store i64 2, ptr %t25
  %t26 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 6
  store i32 3, ptr %t26
  %t27 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 7
  store i32 0, ptr %t27
  %t28 = getelementptr inbounds %jkatems.tensor.desc, ptr %x, i64 0, i32 0
  %t29 = load ptr, ptr %t28
  %t30 = getelementptr inbounds [2 x i32], ptr %t29, i64 0, i64 0
  %t31 = load i32, ptr %t30
  %t32 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  %t33 = load ptr, ptr %t32
  %t34 = getelementptr inbounds [4 x i32], ptr %t33, i64 0, i64 0
  %t35 = load i32, ptr %t34
  %t36 = mul i32 %t31, %t35
  %t37 = getelementptr inbounds %jkatems.tensor.desc, ptr %x, i64 0, i32 0
  %t38 = load ptr, ptr %t37
  %t39 = getelementptr inbounds [2 x i32], ptr %t38, i64 0, i64 1
  %t40 = load i32, ptr %t39
  %t41 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  %t42 = load ptr, ptr %t41
  %t43 = getelementptr inbounds [4 x i32], ptr %t42, i64 0, i64 2
  %t44 = load i32, ptr %t43
  %t45 = mul i32 %t40, %t44
  %t46 = add i32 %t36, %t45
  %t47 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 0
  %t48 = load ptr, ptr %t47
  %t49 = getelementptr inbounds [2 x i32], ptr %t48, i64 0, i64 0
  store i32 %t46, ptr %t49
  %t50 = getelementptr inbounds %jkatems.tensor.desc, ptr %x, i64 0, i32 0
  %t51 = load ptr, ptr %t50
  %t52 = getelementptr inbounds [2 x i32], ptr %t51, i64 0, i64 0
  %t53 = load i32, ptr %t52
  %t54 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  %t55 = load ptr, ptr %t54
  %t56 = getelementptr inbounds [4 x i32], ptr %t55, i64 0, i64 1
  %t57 = load i32, ptr %t56
  %t58 = mul i32 %t53, %t57
  %t59 = getelementptr inbounds %jkatems.tensor.desc, ptr %x, i64 0, i32 0
  %t60 = load ptr, ptr %t59
  %t61 = getelementptr inbounds [2 x i32], ptr %t60, i64 0, i64 1
  %t62 = load i32, ptr %t61
  %t63 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  %t64 = load ptr, ptr %t63
  %t65 = getelementptr inbounds [4 x i32], ptr %t64, i64 0, i64 3
  %t66 = load i32, ptr %t65
  %t67 = mul i32 %t62, %t66
  %t68 = add i32 %t58, %t67
  %t69 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 0
  %t70 = load ptr, ptr %t69
  %t71 = getelementptr inbounds [2 x i32], ptr %t70, i64 0, i64 1
  store i32 %t68, ptr %t71
  %t72 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 0
  %t73 = load ptr, ptr %t72
  %t74 = getelementptr inbounds [2 x i32], ptr %t73, i64 0, i64 0
  %t75 = load i32, ptr %t74
  %t76 = getelementptr inbounds %jkatems.tensor.desc, ptr %__jkatems.ret, i64 0, i32 0
  %t77 = load ptr, ptr %t76
  %t78 = getelementptr inbounds [2 x i32], ptr %t77, i64 0, i64 0
  store i32 %t75, ptr %t78
  %t79 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 0
  %t80 = load ptr, ptr %t79
  %t81 = getelementptr inbounds [2 x i32], ptr %t80, i64 0, i64 1
  %t82 = load i32, ptr %t81
  %t83 = getelementptr inbounds %jkatems.tensor.desc, ptr %__jkatems.ret, i64 0, i32 0
  %t84 = load ptr, ptr %t83
  %t85 = getelementptr inbounds [2 x i32], ptr %t84, i64 0, i64 1
  store i32 %t82, ptr %t85
  %t86 = getelementptr inbounds %jkatems.tensor.desc, ptr %tmp.tensor.desc.1, i64 0, i32 0
  %t87 = load ptr, ptr %t86
  call void @free(ptr %t87)
  %t88 = getelementptr inbounds %jkatems.tensor.desc, ptr %weights.tensor.desc.0, i64 0, i32 0
  %t89 = load ptr, ptr %t88
  call void @free(ptr %t89)
  ret void
}

@.jkatems.main.tensor.shape.0 = private unnamed_addr constant [2 x i64] [i64 1, i64 2]
@.jkatems.main.tensor.strides.1 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.main.tensor.shape.2 = private unnamed_addr constant [2 x i64] [i64 1, i64 2]
@.jkatems.main.tensor.strides.3 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.main.str.4 = private unnamed_addr constant [28 x i8] c"Tensor<Int32, shape=[1, 2]>\00"
define i32 @main() {
entry:
  %input.tensor.data.0 = call ptr @malloc(i64 8)
  %input.tensor.desc.0 = alloca %jkatems.tensor.desc
  %t0 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 0
  store ptr %input.tensor.data.0, ptr %t0
  %t1 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.0, ptr %t1
  %t2 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.1, ptr %t2
  %t3 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 3
  store ptr null, ptr %t3
  %t4 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 4
  store i64 2, ptr %t4
  %t5 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 5
  store i64 2, ptr %t5
  %t6 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 6
  store i32 3, ptr %t6
  %t7 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 7
  store i32 0, ptr %t7
  %t8 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 0
  %t9 = load ptr, ptr %t8
  %t10 = getelementptr inbounds [2 x i32], ptr %t9, i64 0, i64 0
  store i32 4, ptr %t10
  %t11 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 0
  %t12 = load ptr, ptr %t11
  %t13 = getelementptr inbounds [2 x i32], ptr %t12, i64 0, i64 1
  store i32 5, ptr %t13
  %output.tensor.data.1 = call ptr @malloc(i64 8)
  %output.tensor.desc.1 = alloca %jkatems.tensor.desc
  %t14 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 0
  store ptr %output.tensor.data.1, ptr %t14
  %t15 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.2, ptr %t15
  %t16 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.3, ptr %t16
  %t17 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 3
  store ptr null, ptr %t17
  %t18 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 4
  store i64 2, ptr %t18
  %t19 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 5
  store i64 2, ptr %t19
  %t20 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 6
  store i32 3, ptr %t20
  %t21 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 7
  store i32 0, ptr %t21
  call void @Linear.apply(ptr %output.tensor.desc.1, ptr %input.tensor.desc.0)
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.string, ptr @.jkatems.main.str.4)
  %t22 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 0
  %t23 = load ptr, ptr %t22
  %t24 = getelementptr inbounds [2 x i32], ptr %t23, i64 0, i64 0
  %t25 = load i32, ptr %t24
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t25)
  %t26 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 0
  %t27 = load ptr, ptr %t26
  %t28 = getelementptr inbounds [2 x i32], ptr %t27, i64 0, i64 1
  %t29 = load i32, ptr %t28
  call i32 (ptr, ...) @printf(ptr @.jkatems.print.i32, i32 %t29)
  %t30 = getelementptr inbounds %jkatems.tensor.desc, ptr %output.tensor.desc.1, i64 0, i32 0
  %t31 = load ptr, ptr %t30
  call void @free(ptr %t31)
  %t32 = getelementptr inbounds %jkatems.tensor.desc, ptr %input.tensor.desc.0, i64 0, i32 0
  %t33 = load ptr, ptr %t32
  call void @free(ptr %t33)
  ret i32 0
}

