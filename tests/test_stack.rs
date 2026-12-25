// tests/test_stack.rs
use cli_stack::Stack; // replace if your Cargo.toml package name differs

#[test]
fn new_initializes_empty_stack_with_head_minus_one() {
    let stack = Stack::new(3);
    assert_eq!(stack.get_head(), -1);
    assert_eq!(stack.peek(), None);
}

#[test]
fn pop_on_empty_stack_returns_none_and_keeps_head() {
    let mut stack = Stack::new(3);
    assert_eq!(stack.pop(), None);
    assert_eq!(stack.get_head(), -1);
}

#[test]
fn peek_on_empty_stack_returns_none() {
    let stack = Stack::new(3);
    assert_eq!(stack.peek(), None);
}

#[test]
fn push_and_peek_update_head_without_removing() {
    let mut stack = Stack::new(3);

    assert_eq!(stack.push(1.5), Some(0));
    assert_eq!(stack.get_head(), 0);
    assert_eq!(stack.peek(), Some(1.5));

    assert_eq!(stack.push(-2.25), Some(1));
    assert_eq!(stack.get_head(), 1);
    assert_eq!(stack.peek(), Some(-2.25));
}

#[test]
fn lifo_order_on_pop_and_head_tracking() {
    let mut stack = Stack::new(4);
    assert_eq!(stack.push(10.0), Some(0));
    assert_eq!(stack.push(20.0), Some(1));
    assert_eq!(stack.push(30.0), Some(2));

    assert_eq!(stack.pop(), Some(30.0));
    assert_eq!(stack.get_head(), 1);
    assert_eq!(stack.peek(), Some(20.0));

    assert_eq!(stack.pop(), Some(20.0));
    assert_eq!(stack.get_head(), 0);
    assert_eq!(stack.peek(), Some(10.0));

    assert_eq!(stack.pop(), Some(10.0));
    assert_eq!(stack.get_head(), -1);
    assert_eq!(stack.peek(), None);

    assert_eq!(stack.pop(), None);
    assert_eq!(stack.get_head(), -1);
}

#[test]
fn push_beyond_capacity_returns_none_and_preserves_state() {
    let mut stack = Stack::new(2);

    assert_eq!(stack.push(1.0), Some(0));
    assert_eq!(stack.push(2.0), Some(1));

    // Stack is full; extra push must be rejected.
    assert_eq!(stack.push(3.0), None);
    assert_eq!(stack.get_head(), 1);
    assert_eq!(stack.peek(), Some(2.0));

    // Existing elements must remain intact.
    assert_eq!(stack.pop(), Some(2.0));
    assert_eq!(stack.pop(), Some(1.0));
    assert_eq!(stack.pop(), None);
}

#[test]
fn zero_capacity_stack_rejects_push() {
    let mut stack = Stack::new(0);

    assert_eq!(stack.get_head(), -1);
    assert_eq!(stack.peek(), None);
    assert_eq!(stack.push(1.0), None);
    assert_eq!(stack.get_head(), -1);
    assert_eq!(stack.pop(), None);
}

#[test]
fn interleaved_push_peek_and_pop() {
    let mut stack = Stack::new(3);

    assert_eq!(stack.push(1.0), Some(0));
    assert_eq!(stack.push(2.0), Some(1));
    assert_eq!(stack.pop(), Some(2.0));
    assert_eq!(stack.push(3.0), Some(1));
    assert_eq!(stack.push(4.0), Some(2));
    assert_eq!(stack.push(5.0), None); // full again
    assert_eq!(stack.peek(), Some(4.0));
    assert_eq!(stack.pop(), Some(4.0));
    assert_eq!(stack.pop(), Some(3.0));
    assert_eq!(stack.pop(), Some(1.0));
    assert_eq!(stack.get_head(), -1);
}

#[test]
fn reuse_after_draining_to_empty() {
    let mut stack = Stack::new(2);

    assert_eq!(stack.push(5.0), Some(0));
    assert_eq!(stack.push(6.0), Some(1));
    assert_eq!(stack.pop(), Some(6.0));
    assert_eq!(stack.pop(), Some(5.0));
    assert_eq!(stack.get_head(), -1);

    assert_eq!(stack.push(7.0), Some(0));
    assert_eq!(stack.push(8.0), Some(1));
    assert_eq!(stack.push(9.0), None);
    assert_eq!(stack.pop(), Some(8.0));
    assert_eq!(stack.pop(), Some(7.0));
}

#[test]
fn float_special_values_infinities_and_signed_zero() {
    let mut stack = Stack::new(4);

    assert_eq!(stack.push(f32::INFINITY), Some(0));
    assert_eq!(stack.push(f32::NEG_INFINITY), Some(1));
    assert_eq!(stack.push(-0.0_f32), Some(2));
    assert_eq!(stack.push(f32::NAN), Some(3));

    let top_nan = stack.pop().expect("expected NaN");
    assert!(top_nan.is_nan());

    let zero = stack.pop().expect("expected -0.0");
    assert_eq!(zero, 0.0);
    assert!(zero.is_sign_negative());

    assert_eq!(stack.pop(), Some(f32::NEG_INFINITY));
    assert_eq!(stack.pop(), Some(f32::INFINITY));
}

#[test]
fn peek_handles_nan_without_panicking() {
    let mut stack = Stack::new(1);
    assert_eq!(stack.push(f32::NAN), Some(0));
    let top = stack.peek().expect("expected Some(NaN)");
    assert!(top.is_nan());
}

#[test]
#[should_panic]
fn negative_capacity_panics_on_construction() {
    let _stack = Stack::new(-1);
}