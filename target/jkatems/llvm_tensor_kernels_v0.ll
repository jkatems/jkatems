; ModuleID = 'jkatems'
source_filename = "jkatems"

%jkatems.tensor.desc = type { ptr, ptr, ptr, ptr, i64, i64, i32, i32 }

declare ptr @jkt_runtime_version()
declare void @jkt_runtime_diagnostics()
declare ptr @jkt_arena_create()
declare void @jkt_arena_reset(ptr)
declare void @jkt_arena_destroy(ptr)
declare void @jkt_print_bool(i8)
declare void @jkt_print_i64(i64)
declare void @jkt_print_u64(i64)
declare void @jkt_print_f64(double)
declare void @jkt_print_string(ptr)
declare ptr @jkt_tensor_alloc(i64)
declare ptr @jkt_tensor_alloc_in_arena(ptr, i64)
declare void @jkt_tensor_free(ptr)
declare void @jkt_tensor_retain(ptr)
declare void @jkt_tensor_release(ptr)
declare i64 @jkt_tensor_ref_count(ptr)
declare i64 @jkt_tensor_live_allocations()
declare i64 @jkt_tensor_live_bytes()
declare i64 @jkt_tensor_total_allocation_count()
declare i64 @jkt_tensor_total_free_count()
declare void @jkt_tensor_copy(ptr, ptr)
declare void @jkt_tensor_assign(ptr, ptr)
declare void @jkt_tensor_print(ptr)
declare void @jkt_tensor_matmul(ptr, ptr, ptr)
declare void @jkt_tensor_relu(ptr, ptr)
declare void @jkt_tensor_softmax(ptr, ptr)
declare i8 @jkt_read_i8(ptr)
declare i16 @jkt_read_i16(ptr)
declare i32 @jkt_read_i32(ptr)
declare i64 @jkt_read_i64(ptr)
declare i8 @jkt_read_u8(ptr)
declare i16 @jkt_read_u16(ptr)
declare i32 @jkt_read_u32(ptr)
declare i64 @jkt_read_u64(ptr)
declare float @jkt_read_f32(ptr)
declare double @jkt_read_f64(ptr)
declare i8 @jkt_read_bool(ptr)
declare ptr @jkt_read_string(ptr)

@.jkatems.main.tensor.shape.0 = private unnamed_addr constant [2 x i64] [i64 2, i64 2]
@.jkatems.main.tensor.strides.1 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.main.tensor.shape.2 = private unnamed_addr constant [2 x i64] [i64 2, i64 2]
@.jkatems.main.tensor.strides.3 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.main.tensor.shape.4 = private unnamed_addr constant [2 x i64] [i64 2, i64 2]
@.jkatems.main.tensor.strides.5 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.main.tensor.shape.6 = private unnamed_addr constant [2 x i64] [i64 2, i64 2]
@.jkatems.main.tensor.strides.7 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.main.tensor.shape.8 = private unnamed_addr constant [2 x i64] [i64 2, i64 2]
@.jkatems.main.tensor.strides.9 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.main.tensor.shape.10 = private unnamed_addr constant [2 x i64] [i64 1, i64 2]
@.jkatems.main.tensor.strides.11 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
@.jkatems.main.tensor.shape.12 = private unnamed_addr constant [2 x i64] [i64 1, i64 2]
@.jkatems.main.tensor.strides.13 = private unnamed_addr constant [2 x i64] [i64 2, i64 1]
define i32 @main() {
entry:
  %__jkatems.arena = call ptr @jkt_arena_create()
  %a.tensor.data.0 = call ptr @jkt_tensor_alloc_in_arena(ptr %__jkatems.arena, i64 16)
  %a.tensor.desc.0 = alloca %jkatems.tensor.desc
  %t0 = getelementptr inbounds %jkatems.tensor.desc, ptr %a.tensor.desc.0, i64 0, i32 0
  store ptr %a.tensor.data.0, ptr %t0
  %t1 = getelementptr inbounds %jkatems.tensor.desc, ptr %a.tensor.desc.0, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.0, ptr %t1
  %t2 = getelementptr inbounds %jkatems.tensor.desc, ptr %a.tensor.desc.0, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.1, ptr %t2
  %t3 = getelementptr inbounds %jkatems.tensor.desc, ptr %a.tensor.desc.0, i64 0, i32 3
  store ptr null, ptr %t3
  %t4 = getelementptr inbounds %jkatems.tensor.desc, ptr %a.tensor.desc.0, i64 0, i32 4
  store i64 2, ptr %t4
  %t5 = getelementptr inbounds %jkatems.tensor.desc, ptr %a.tensor.desc.0, i64 0, i32 5
  store i64 4, ptr %t5
  %t6 = getelementptr inbounds %jkatems.tensor.desc, ptr %a.tensor.desc.0, i64 0, i32 6
  store i32 3, ptr %t6
  %t7 = getelementptr inbounds %jkatems.tensor.desc, ptr %a.tensor.desc.0, i64 0, i32 7
  store i32 0, ptr %t7
  %t8 = getelementptr inbounds %jkatems.tensor.desc, ptr %a.tensor.desc.0, i64 0, i32 0
  %t9 = load ptr, ptr %t8
  %t10 = getelementptr inbounds [4 x i32], ptr %t9, i64 0, i64 0
  store i32 1, ptr %t10
  %t11 = getelementptr inbounds %jkatems.tensor.desc, ptr %a.tensor.desc.0, i64 0, i32 0
  %t12 = load ptr, ptr %t11
  %t13 = getelementptr inbounds [4 x i32], ptr %t12, i64 0, i64 1
  store i32 2, ptr %t13
  %t14 = getelementptr inbounds %jkatems.tensor.desc, ptr %a.tensor.desc.0, i64 0, i32 0
  %t15 = load ptr, ptr %t14
  %t16 = getelementptr inbounds [4 x i32], ptr %t15, i64 0, i64 2
  store i32 3, ptr %t16
  %t17 = getelementptr inbounds %jkatems.tensor.desc, ptr %a.tensor.desc.0, i64 0, i32 0
  %t18 = load ptr, ptr %t17
  %t19 = getelementptr inbounds [4 x i32], ptr %t18, i64 0, i64 3
  store i32 4, ptr %t19
  %b.tensor.data.1 = call ptr @jkt_tensor_alloc_in_arena(ptr %__jkatems.arena, i64 16)
  %b.tensor.desc.1 = alloca %jkatems.tensor.desc
  %t20 = getelementptr inbounds %jkatems.tensor.desc, ptr %b.tensor.desc.1, i64 0, i32 0
  store ptr %b.tensor.data.1, ptr %t20
  %t21 = getelementptr inbounds %jkatems.tensor.desc, ptr %b.tensor.desc.1, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.2, ptr %t21
  %t22 = getelementptr inbounds %jkatems.tensor.desc, ptr %b.tensor.desc.1, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.3, ptr %t22
  %t23 = getelementptr inbounds %jkatems.tensor.desc, ptr %b.tensor.desc.1, i64 0, i32 3
  store ptr null, ptr %t23
  %t24 = getelementptr inbounds %jkatems.tensor.desc, ptr %b.tensor.desc.1, i64 0, i32 4
  store i64 2, ptr %t24
  %t25 = getelementptr inbounds %jkatems.tensor.desc, ptr %b.tensor.desc.1, i64 0, i32 5
  store i64 4, ptr %t25
  %t26 = getelementptr inbounds %jkatems.tensor.desc, ptr %b.tensor.desc.1, i64 0, i32 6
  store i32 3, ptr %t26
  %t27 = getelementptr inbounds %jkatems.tensor.desc, ptr %b.tensor.desc.1, i64 0, i32 7
  store i32 0, ptr %t27
  %t28 = getelementptr inbounds %jkatems.tensor.desc, ptr %b.tensor.desc.1, i64 0, i32 0
  %t29 = load ptr, ptr %t28
  %t30 = getelementptr inbounds [4 x i32], ptr %t29, i64 0, i64 0
  store i32 5, ptr %t30
  %t31 = getelementptr inbounds %jkatems.tensor.desc, ptr %b.tensor.desc.1, i64 0, i32 0
  %t32 = load ptr, ptr %t31
  %t33 = getelementptr inbounds [4 x i32], ptr %t32, i64 0, i64 1
  store i32 6, ptr %t33
  %t34 = getelementptr inbounds %jkatems.tensor.desc, ptr %b.tensor.desc.1, i64 0, i32 0
  %t35 = load ptr, ptr %t34
  %t36 = getelementptr inbounds [4 x i32], ptr %t35, i64 0, i64 2
  store i32 7, ptr %t36
  %t37 = getelementptr inbounds %jkatems.tensor.desc, ptr %b.tensor.desc.1, i64 0, i32 0
  %t38 = load ptr, ptr %t37
  %t39 = getelementptr inbounds [4 x i32], ptr %t38, i64 0, i64 3
  store i32 8, ptr %t39
  %product.tensor.data.2 = call ptr @jkt_tensor_alloc_in_arena(ptr %__jkatems.arena, i64 16)
  %product.tensor.desc.2 = alloca %jkatems.tensor.desc
  %t40 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 0
  store ptr %product.tensor.data.2, ptr %t40
  %t41 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.4, ptr %t41
  %t42 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.5, ptr %t42
  %t43 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 3
  store ptr null, ptr %t43
  %t44 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 4
  store i64 2, ptr %t44
  %t45 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 5
  store i64 4, ptr %t45
  %t46 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 6
  store i32 3, ptr %t46
  %t47 = getelementptr inbounds %jkatems.tensor.desc, ptr %product.tensor.desc.2, i64 0, i32 7
  store i32 0, ptr %t47
  call void @jkt_tensor_matmul(ptr %product.tensor.desc.2, ptr %a.tensor.desc.0, ptr %b.tensor.desc.1)
  %signed_values.tensor.data.3 = call ptr @jkt_tensor_alloc_in_arena(ptr %__jkatems.arena, i64 16)
  %signed_values.tensor.desc.3 = alloca %jkatems.tensor.desc
  %t48 = getelementptr inbounds %jkatems.tensor.desc, ptr %signed_values.tensor.desc.3, i64 0, i32 0
  store ptr %signed_values.tensor.data.3, ptr %t48
  %t49 = getelementptr inbounds %jkatems.tensor.desc, ptr %signed_values.tensor.desc.3, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.6, ptr %t49
  %t50 = getelementptr inbounds %jkatems.tensor.desc, ptr %signed_values.tensor.desc.3, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.7, ptr %t50
  %t51 = getelementptr inbounds %jkatems.tensor.desc, ptr %signed_values.tensor.desc.3, i64 0, i32 3
  store ptr null, ptr %t51
  %t52 = getelementptr inbounds %jkatems.tensor.desc, ptr %signed_values.tensor.desc.3, i64 0, i32 4
  store i64 2, ptr %t52
  %t53 = getelementptr inbounds %jkatems.tensor.desc, ptr %signed_values.tensor.desc.3, i64 0, i32 5
  store i64 4, ptr %t53
  %t54 = getelementptr inbounds %jkatems.tensor.desc, ptr %signed_values.tensor.desc.3, i64 0, i32 6
  store i32 3, ptr %t54
  %t55 = getelementptr inbounds %jkatems.tensor.desc, ptr %signed_values.tensor.desc.3, i64 0, i32 7
  store i32 0, ptr %t55
  %t56 = sub i32 0, 1
  %t57 = getelementptr inbounds %jkatems.tensor.desc, ptr %signed_values.tensor.desc.3, i64 0, i32 0
  %t58 = load ptr, ptr %t57
  %t59 = getelementptr inbounds [4 x i32], ptr %t58, i64 0, i64 0
  store i32 %t56, ptr %t59
  %t60 = getelementptr inbounds %jkatems.tensor.desc, ptr %signed_values.tensor.desc.3, i64 0, i32 0
  %t61 = load ptr, ptr %t60
  %t62 = getelementptr inbounds [4 x i32], ptr %t61, i64 0, i64 1
  store i32 2, ptr %t62
  %t63 = sub i32 0, 3
  %t64 = getelementptr inbounds %jkatems.tensor.desc, ptr %signed_values.tensor.desc.3, i64 0, i32 0
  %t65 = load ptr, ptr %t64
  %t66 = getelementptr inbounds [4 x i32], ptr %t65, i64 0, i64 2
  store i32 %t63, ptr %t66
  %t67 = getelementptr inbounds %jkatems.tensor.desc, ptr %signed_values.tensor.desc.3, i64 0, i32 0
  %t68 = load ptr, ptr %t67
  %t69 = getelementptr inbounds [4 x i32], ptr %t68, i64 0, i64 3
  store i32 4, ptr %t69
  %activated.tensor.data.4 = call ptr @jkt_tensor_alloc_in_arena(ptr %__jkatems.arena, i64 16)
  %activated.tensor.desc.4 = alloca %jkatems.tensor.desc
  %t70 = getelementptr inbounds %jkatems.tensor.desc, ptr %activated.tensor.desc.4, i64 0, i32 0
  store ptr %activated.tensor.data.4, ptr %t70
  %t71 = getelementptr inbounds %jkatems.tensor.desc, ptr %activated.tensor.desc.4, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.8, ptr %t71
  %t72 = getelementptr inbounds %jkatems.tensor.desc, ptr %activated.tensor.desc.4, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.9, ptr %t72
  %t73 = getelementptr inbounds %jkatems.tensor.desc, ptr %activated.tensor.desc.4, i64 0, i32 3
  store ptr null, ptr %t73
  %t74 = getelementptr inbounds %jkatems.tensor.desc, ptr %activated.tensor.desc.4, i64 0, i32 4
  store i64 2, ptr %t74
  %t75 = getelementptr inbounds %jkatems.tensor.desc, ptr %activated.tensor.desc.4, i64 0, i32 5
  store i64 4, ptr %t75
  %t76 = getelementptr inbounds %jkatems.tensor.desc, ptr %activated.tensor.desc.4, i64 0, i32 6
  store i32 3, ptr %t76
  %t77 = getelementptr inbounds %jkatems.tensor.desc, ptr %activated.tensor.desc.4, i64 0, i32 7
  store i32 0, ptr %t77
  call void @jkt_tensor_relu(ptr %activated.tensor.desc.4, ptr %signed_values.tensor.desc.3)
  %logits.tensor.data.5 = call ptr @jkt_tensor_alloc_in_arena(ptr %__jkatems.arena, i64 16)
  %logits.tensor.desc.5 = alloca %jkatems.tensor.desc
  %t78 = getelementptr inbounds %jkatems.tensor.desc, ptr %logits.tensor.desc.5, i64 0, i32 0
  store ptr %logits.tensor.data.5, ptr %t78
  %t79 = getelementptr inbounds %jkatems.tensor.desc, ptr %logits.tensor.desc.5, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.10, ptr %t79
  %t80 = getelementptr inbounds %jkatems.tensor.desc, ptr %logits.tensor.desc.5, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.11, ptr %t80
  %t81 = getelementptr inbounds %jkatems.tensor.desc, ptr %logits.tensor.desc.5, i64 0, i32 3
  store ptr null, ptr %t81
  %t82 = getelementptr inbounds %jkatems.tensor.desc, ptr %logits.tensor.desc.5, i64 0, i32 4
  store i64 2, ptr %t82
  %t83 = getelementptr inbounds %jkatems.tensor.desc, ptr %logits.tensor.desc.5, i64 0, i32 5
  store i64 2, ptr %t83
  %t84 = getelementptr inbounds %jkatems.tensor.desc, ptr %logits.tensor.desc.5, i64 0, i32 6
  store i32 10, ptr %t84
  %t85 = getelementptr inbounds %jkatems.tensor.desc, ptr %logits.tensor.desc.5, i64 0, i32 7
  store i32 0, ptr %t85
  %t86 = getelementptr inbounds %jkatems.tensor.desc, ptr %logits.tensor.desc.5, i64 0, i32 0
  %t87 = load ptr, ptr %t86
  %t88 = getelementptr inbounds [2 x double], ptr %t87, i64 0, i64 0
  store double 0.0, ptr %t88
  %t89 = getelementptr inbounds %jkatems.tensor.desc, ptr %logits.tensor.desc.5, i64 0, i32 0
  %t90 = load ptr, ptr %t89
  %t91 = getelementptr inbounds [2 x double], ptr %t90, i64 0, i64 1
  store double 1.0, ptr %t91
  %probabilities.tensor.data.6 = call ptr @jkt_tensor_alloc_in_arena(ptr %__jkatems.arena, i64 16)
  %probabilities.tensor.desc.6 = alloca %jkatems.tensor.desc
  %t92 = getelementptr inbounds %jkatems.tensor.desc, ptr %probabilities.tensor.desc.6, i64 0, i32 0
  store ptr %probabilities.tensor.data.6, ptr %t92
  %t93 = getelementptr inbounds %jkatems.tensor.desc, ptr %probabilities.tensor.desc.6, i64 0, i32 1
  store ptr @.jkatems.main.tensor.shape.12, ptr %t93
  %t94 = getelementptr inbounds %jkatems.tensor.desc, ptr %probabilities.tensor.desc.6, i64 0, i32 2
  store ptr @.jkatems.main.tensor.strides.13, ptr %t94
  %t95 = getelementptr inbounds %jkatems.tensor.desc, ptr %probabilities.tensor.desc.6, i64 0, i32 3
  store ptr null, ptr %t95
  %t96 = getelementptr inbounds %jkatems.tensor.desc, ptr %probabilities.tensor.desc.6, i64 0, i32 4
  store i64 2, ptr %t96
  %t97 = getelementptr inbounds %jkatems.tensor.desc, ptr %probabilities.tensor.desc.6, i64 0, i32 5
  store i64 2, ptr %t97
  %t98 = getelementptr inbounds %jkatems.tensor.desc, ptr %probabilities.tensor.desc.6, i64 0, i32 6
  store i32 10, ptr %t98
  %t99 = getelementptr inbounds %jkatems.tensor.desc, ptr %probabilities.tensor.desc.6, i64 0, i32 7
  store i32 0, ptr %t99
  call void @jkt_tensor_softmax(ptr %probabilities.tensor.desc.6, ptr %logits.tensor.desc.5)
  call void @jkt_tensor_print(ptr %product.tensor.desc.2)
  call void @jkt_tensor_print(ptr %activated.tensor.desc.4)
  call void @jkt_tensor_print(ptr %probabilities.tensor.desc.6)
  call void @jkt_tensor_release(ptr %probabilities.tensor.desc.6)
  call void @jkt_tensor_release(ptr %logits.tensor.desc.5)
  call void @jkt_tensor_release(ptr %activated.tensor.desc.4)
  call void @jkt_tensor_release(ptr %signed_values.tensor.desc.3)
  call void @jkt_tensor_release(ptr %product.tensor.desc.2)
  call void @jkt_tensor_release(ptr %b.tensor.desc.1)
  call void @jkt_tensor_release(ptr %a.tensor.desc.0)
  call void @jkt_arena_destroy(ptr %__jkatems.arena)
  ret i32 0
}

