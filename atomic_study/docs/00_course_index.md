# Rust 原子操作后续课程总目录

本文是后续课程的导航。前置内容见 [原子操作教程笔记](atomic_operations_tutorial.md)。

## 课程主线

本课程继续沿用五层结构：

```text
对象层：
有哪些对象，例如线程、内存位置、原子变量。

结构层：
对象之间如何交错、冲突、同步。

观测层：
真实机器上能观察到什么，为什么执行顺序不等于可见顺序。

建模层：
Rust / C++ 风格内存模型如何抽象真实机器。

求解与实现层：
如何写 Rust 代码，如何选择 Ordering，如何判断是否该用原子。
```

## 后续模块

### 01 现代体系结构底座

解决问题：

> 为什么“线程 A 已经执行了写入”不等于“线程 B 已经能看见这个写入”？

重点对象：

- core
- 私有缓存
- cache line
- store buffer
- load buffer
- 缓存一致性协议
- 乱序执行
- memory fence

### 02 Rust 原子 API 地图

解决问题：

> Rust 到底给了哪些原子类型和原子操作？

重点对象：

- `AtomicBool`
- `AtomicUsize`
- `AtomicPtr`
- `load`
- `store`
- `fetch_add`
- `swap`
- `compare_exchange`

### 03 `Relaxed`

解决问题：

> 如果 `Relaxed` 不建立跨变量顺序，那它到底保证什么？

重点结论：

> `Relaxed` 保证原子变量自己的操作合法、完整，并且每个原子变量有自己的修改顺序；但它不把这个原子操作周围的普通内存操作一起发布出去。

### 04 `Release` / `Acquire`

解决问题：

> `ready.store(true, Release)` 和 `ready.load(Acquire)` 为什么能把 `data` 和 `ready` 关联起来？

重点结构：

```text
线程 A：
写 data
Release 写 ready

线程 B：
Acquire 读 ready
读 data
```

### 05 `SeqCst`、CAS 与无锁思维

解决问题：

> 最强内存顺序是什么？比较并交换为什么是原子操作中的关键工具？

重点对象：

- `SeqCst`
- 全局单一顺序
- `compare_exchange`
- CAS 循环
- ABA 问题的入口
- lock-free 与 wait-free 的区别

### 06 模式、取舍与常见误解

解决问题：

> 什么时候用原子，什么时候用 `Mutex`？

重点判断：

- 一个独立计数器适合原子
- 一个停止标志适合 `AtomicBool`
- 多字段不变量通常适合 `Mutex`
- 复杂所有权和生命周期问题不要硬用原子绕开

### 07 练习题与回收清单

解决问题：

> 如何确认自己真的能独立推理和使用原子操作？

包含：

- 分层自测题
- 代码阅读题
- Ordering 选择题
- 常见误解清单
- 能力清单

## 示例程序对应关系

```text
01_counter_relaxed
  对应：fetch_add、Relaxed、独立计数器

02_stop_flag_relaxed
  对应：AtomicBool、停止开关、Relaxed

03_publish_subscribe_release_acquire
  对应：ready/data、Release/Acquire

04_relaxed_store_buffering
  对应：Relaxed 不能建立跨变量全局顺序

05_compare_exchange_once
  对应：compare_exchange、一次性抢占

06_mutex_for_compound_invariant
  对应：多字段不变量为什么更适合 Mutex
```

## 建议学习顺序

1. 先重读今天的总结：原子性和可见性不是一回事。
2. 读 `01_architecture_foundation.md`，补上体系结构直觉。
3. 读 `02_rust_atomic_api.md`，把 Rust API 和结构层对象对应起来。
4. 跑 `01_counter_relaxed` 和 `02_stop_flag_relaxed`。
5. 读 `03_ordering_relaxed.md`，理解 `Relaxed` 的边界。
6. 读 `04_release_acquire.md`，理解发布-获取。
7. 跑 `03_publish_subscribe_release_acquire`。
8. 读 `05_seqcst_cas_lockfree.md` 和 `06_patterns_and_misunderstandings.md`。
9. 做 `07_exercises.md`。

