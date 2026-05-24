# 05 `SeqCst`、CAS 与无锁思维

当前问题型别：建模问题 + 实现问题。

当前层：建模层 / 求解与实现层。

## 这一层在解决什么问题

这一层回答：

> 最强的内存顺序是什么？为什么 `compare_exchange` 是原子操作里的关键工具？

## 当前已经掌握了什么

已经掌握：

```text
Relaxed：
只管原子变量自己。

Release/Acquire：
建立发布-获取同步。
```

## 接下来要补哪座桥

要补的桥：

```text
局部同步关系
  ↓
更强的全局推理方式
  ↓
CAS 和无锁算法的入口
```

为什么必须补：

> 许多复杂原子算法不是只靠一次 load/store，而是靠“观察当前值，如果没变就更新”的循环。

## 定义：`SeqCst`

`SeqCst` 是 sequentially consistent 的缩写。

直觉定义：

> 所有 `SeqCst` 原子操作表现得像被放进一个全局单一顺序里，并且这个顺序与每个线程自己的程序顺序兼容。

它解决的问题：

```text
让跨线程推理更接近“大家看到同一条原子操作时间线”。
```

它的便利：

```text
最容易先学
最容易推理
适合教学和保守实现
```

它的代价：

```text
约束更强
可能限制编译器和 CPU 优化
在弱内存架构上可能更贵
```

## `SeqCst` 不是锁

`SeqCst` 仍然是原子操作的内存顺序，不是互斥锁。

它不自动提供：

```text
多字段临界区
复杂不变量保护
阻塞等待
条件变量
```

如果需要保护一组数据的一致性，通常先考虑 `Mutex`。

## 定义：CAS

CAS 是 compare-and-swap 或 compare-and-set 的泛称。Rust 里主要接口是：

```rust
compare_exchange
compare_exchange_weak
```

定义：

> 比较当前值是否等于 expected；如果相等，就把它改成 new；如果不相等，就失败并返回实际看到的值。

它为什么重要：

> CAS 让“基于当前值决定是否更新”这个动作成为原子的。

## 抽象解释

普通逻辑：

```text
读当前值
如果当前值符合预期
写入新值
```

问题：

```text
读和写之间可能被其他线程插入。
```

CAS：

```text
原子地完成：
如果当前值还是我刚才以为的那个值，就更新。
否则告诉我实际值，我重新考虑。
```

## 最小具体例子：一次性抢占

目标：

```text
多个线程竞争成为唯一 winner。
```

共享状态：

```text
claimed = false
winner = usize::MAX
```

线程逻辑：

```text
如果 claimed 仍然是 false，就把它改成 true。
成功的人写入 winner。
失败的人退出。
```

Rust 形态：

```rust
if claimed
    .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
    .is_ok()
{
    winner.store(thread_id, Ordering::Relaxed);
}
```

这里的重点不是 winner 的发布模式，而是：

```text
只有一个线程能把 claimed 从 false 改成 true。
```

## CAS 循环

很多无锁更新长这样：

```rust
loop {
    let old = value.load(Ordering::Acquire);
    let new = compute_new(old);

    match value.compare_exchange_weak(
        old,
        new,
        Ordering::AcqRel,
        Ordering::Acquire,
    ) {
        Ok(_) => break,
        Err(_) => continue,
    }
}
```

为什么需要循环：

```text
在你读 old 后，别的线程可能已经改了 value。
CAS 失败后，你必须基于新状态重新计算。
```

## `compare_exchange_weak`

`compare_exchange_weak` 允许“虚假失败”。

定义：

> 即使当前值等于 expected，它也可能失败。

为什么存在：

> 某些硬件上 weak 版本可以更高效地映射到底层指令。

使用方式：

> 通常放在循环里。

## ABA 问题入口

ABA 问题：

```text
线程 T1 读到值 A
线程 T2 把 A 改成 B，又改回 A
线程 T1 做 CAS，发现还是 A，于是以为没变过
```

但实际上中间发生过变化。

这在指针和无锁数据结构中很重要。

当前只需要知道：

> CAS 不是无锁算法的终点，它只是入口。

## lock-free 与 wait-free

定义：

```text
lock-free：
系统整体总有某个线程能继续推进。

wait-free：
每个线程都能在有限步内完成自己的操作。
```

关系：

> wait-free 比 lock-free 更强。

初学建议：

> 不要因为会 CAS 就急着手写复杂无锁数据结构。先能判断现有工具的适用边界。

## 回收到总图

```text
SeqCst：
最强、最好推理、可能更贵。

CAS：
原子地“检查当前值并条件更新”。

无锁算法：
围绕 CAS 和内存顺序构造，但还要处理 ABA、内存回收和进展保证。
```

## 小检查

1. `SeqCst` 是不是锁？
2. CAS 比普通 `load` 后 `store` 多保证了什么？
3. 为什么 CAS 常常要写成循环？
4. `compare_exchange_weak` 为什么可以虚假失败？

