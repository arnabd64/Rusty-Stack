pub struct Stack {
    head: i32,
    capacity: i32,
    stack: Vec<f32>
}

impl Stack {
    /* constructor */
    pub fn new(capacity: i32) -> Self {
        Self {
            head: -1,
            capacity: capacity,
            stack: Vec::with_capacity(capacity as usize)
        }
    }

    /* get head */
    pub fn get_head(&self) -> i32 {
        self.head
    }

    /* add item to stack */
    pub fn push(&mut self, value: f32) -> Option<i32> {
        match self.head + 1 == self.capacity {
            true => None,
            false => {
                self.stack.push(value);
                self.head += 1;
                Some(self.head)
            }
        }
    }

    /* remove item from stack */
    pub fn pop(&mut self) -> Option<f32> {
        match self.head < 0 {
            true => None,
            false => match self.stack.pop() {
                None => None,
                Some(value) => {
                    self.head -= 1;
                    Some(value)
                }
            }
        }
    }

    /* Look at the item on the top */
    pub fn peek(&self) -> Option<f32> {
        match self.head < 0 {
            true => None,
            false => Some(self.stack[self.head as usize])
        }
    }
}