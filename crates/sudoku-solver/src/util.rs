//! Small combinatorics helpers shared by the technique finders.

use std::ops::ControlFlow;

/// Calls `f` with every `k`-element combination of `items` (in order).
/// Stops early when `f` returns `Break`.
pub fn for_each_combination<T: Copy>(
    items: &[T],
    k: usize,
    f: &mut dyn FnMut(&[T]) -> ControlFlow<()>,
) -> ControlFlow<()> {
    fn rec<T: Copy>(
        items: &[T],
        k: usize,
        start: usize,
        current: &mut Vec<T>,
        f: &mut dyn FnMut(&[T]) -> ControlFlow<()>,
    ) -> ControlFlow<()> {
        if current.len() == k {
            return f(current);
        }
        let needed = k - current.len();
        for i in start..items.len() {
            if items.len() - i < needed {
                break;
            }
            current.push(items[i]);
            rec(items, k, i + 1, current, f)?;
            current.pop();
        }
        ControlFlow::Continue(())
    }
    if k == 0 || k > items.len() {
        return ControlFlow::Continue(());
    }
    rec(items, k, 0, &mut Vec::with_capacity(k), f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let items: Vec<u8> = (0..9).collect();
        let mut n = 0;
        let _ = for_each_combination(&items, 4, &mut |_| {
            n += 1;
            ControlFlow::Continue(())
        });
        assert_eq!(n, 126);
    }
}
