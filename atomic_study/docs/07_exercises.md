# 07 练习题与回收清单

## 使用方式

先不看答案，自己写出推理。每题都按五层回答：

```text
对象层：有哪些对象？
结构层：它们怎么访问共享状态？
观测层：运行时可能观察到什么？
建模层：需要什么同步假设或 Ordering？
实现层：Rust 代码应该怎么写？
```

## 练习 1：判断访问类型

给出以下操作的结构类型：

```rust
flag.load(Ordering::Relaxed);
flag.store(true, Ordering::Relaxed);
counter.fetch_add(1, Ordering::Relaxed);
state.compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire);
```

要求：

> 分别判断是读、写、读-改-写，还是条件读-改-写。

## 练习 2：选择 Ordering

场景：

```text
多个线程只负责增加一个统计计数器。
最后主线程 join 所有工作线程后读取计数器。
```

问题：

> `fetch_add` 可以用什么 Ordering？为什么？

参考答案：

> 通常可以用 `Relaxed`。因为只关心计数器自己的最终值，不用它发布其他数据。`join` 负责等待线程结束，不需要计数器承担发布数据的职责。

## 练习 3：停止标志

场景：

```text
线程 A 循环工作。
线程 B 通知线程 A 停止。
停止后线程 A 不读取任何由线程 B 发布的普通数据。
```

问题：

> `AtomicBool` 的 load/store 可以用什么 Ordering？

参考答案：

> 通常可以用 `Relaxed`。因为只关心 stop 自己是否变成 true。

## 练习 4：发布数据

场景：

```text
线程 A：
data = 42
ready = true

线程 B：
如果 ready == true，就读取 data
```

问题：

> ready 的 store/load 应该如何选择 Ordering？

参考答案：

> 发布端用 `Release` store，获取端用 `Acquire` load。这样当 B 的 Acquire load 读到 A 的 Release store 写入的 true 时，A 在 Release 前写入的 data 对 B 在 Acquire 后的读取可见。

## 练习 5：为什么普通 bool 不行

场景：

```text
一个线程读普通 bool stop。
另一个线程写普通 bool stop。
```

问题：

> 如果 bool 很小，不会写一半，为什么仍然不应该这样跨线程共享？

参考答案：

> 因为问题不只是撕裂。普通 bool 没有跨线程同步语义。无同步的读写冲突在 Rust 中是数据竞争，程序没有合法并发语义；编译器也可以按普通单线程变量优化它。

## 练习 6：Relaxed 的边界

判断：

```text
Relaxed 什么都不保证。
```

对还是错？

参考答案：

> 错。`Relaxed` 保证原子变量自己的访问合法、完整，并且该原子变量有自己的修改顺序。它不保证跨变量同步和普通数据发布。

## 练习 7：Mutex 还是 Atomic

场景：

```rust
struct Totals {
    items: Vec<usize>,
    sum: usize,
}
```

要求始终保持：

```text
sum == items.iter().sum()
```

多个线程会同时追加元素并更新 sum。

问题：

> 应该优先考虑 Atomic 还是 Mutex？

参考答案：

> 优先考虑 `Mutex<Totals>`。因为不变量跨多个字段和一个复杂集合，适合用互斥锁保护整个临界区。

## 练习 8：CAS 的必要性

场景：

```text
多个线程竞争把 state 从 0 改成 1。
只能有一个线程成功。
```

问题：

> 为什么不能写成 load 后如果是 0 就 store 1？

参考答案：

> 因为 load 和 store 之间可能被其他线程插入，多个线程都可能看到 0，然后都认为自己成功。`compare_exchange` 把“检查当前值仍然是 0 并改成 1”合成一个原子条件更新。

## 总结构图

```text
原子操作学习总图

对象层：
线程、内存位置、值、原子变量

结构层：
读、写、读-改-写、交错、冲突访问

观测层：
core、cache line、store buffer、缓存一致性、乱序执行

建模层：
修改顺序、同步关系、Relaxed、Release/Acquire、SeqCst

实现层：
AtomicBool、AtomicUsize、load、store、fetch_add、compare_exchange、Mutex 取舍
```

## 常见误解清单

```text
1. 以为源代码一行就是不可分割动作。
2. 以为同时读也危险。
3. 以为 bool 小，所以跨线程普通读写没问题。
4. 以为原子变量会自动保护旁边的数据。
5. 以为 Relaxed 什么都不保证。
6. 以为 SeqCst 是锁。
7. 以为会 CAS 就能安全写无锁数据结构。
8. 以为不需要理解体系结构也能真正理解内存顺序。
```

## 能力清单

学完后应该能做到：

```text
1. 能解释原子性和可见性顺序的区别。
2. 能把操作分成读、写、读-改-写。
3. 能解释为什么普通 x = x + 1 会丢失更新。
4. 能写 AtomicUsize 计数器。
5. 能写 AtomicBool 停止标志。
6. 能解释 Relaxed 的保证和边界。
7. 能解释 Release/Acquire 的发布-获取关系。
8. 能判断什么时候该用 Mutex。
9. 能读懂 compare_exchange 的成功/失败路径。
10. 能用体系结构直觉解释为什么执行顺序不等于可见顺序。
```

