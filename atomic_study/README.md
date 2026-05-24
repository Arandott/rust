# Rust 原子操作学习区

用于记录和练习 Rust 原子操作相关内容。

## 目标

- 从零建立原子操作的对象、结构、观测、建模和实现框架
- 区分普通操作、原子操作、锁、线程调度和内存顺序
- 能够解释 Rust 中 `Atomic*` 类型、`Ordering` 和常见原子方法的语义
- 能够独立判断什么时候适合用原子操作，什么时候应该使用 `Mutex` 等更高层同步工具

## 当前笔记

- [原子操作教程笔记](docs/atomic_operations_tutorial.md)
- [后续课程总目录](docs/00_course_index.md)

## 后续课程文稿

- [01 现代体系结构底座](docs/01_architecture_foundation.md)
- [02 Rust 原子 API 地图](docs/02_rust_atomic_api.md)
- [03 `Relaxed`：只管原子变量自己](docs/03_ordering_relaxed.md)
- [04 `Release` / `Acquire`：发布与获取](docs/04_release_acquire.md)
- [05 `SeqCst`、CAS 与无锁思维](docs/05_seqcst_cas_lockfree.md)
- [06 模式、取舍与常见误解](docs/06_patterns_and_misunderstandings.md)
- [07 练习题与回收清单](docs/07_exercises.md)

## 示例程序

示例工程位于 [`atomic_examples`](atomic_examples)。

常用命令：

```bash
cd atomic_study/atomic_examples
cargo run --bin 01_counter_relaxed
cargo run --bin 02_stop_flag_relaxed
cargo run --bin 03_publish_subscribe_release_acquire
cargo run --bin 04_relaxed_store_buffering
cargo run --bin 05_compare_exchange_once
cargo run --bin 06_mutex_for_compound_invariant
```
