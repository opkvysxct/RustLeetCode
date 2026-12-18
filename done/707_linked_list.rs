struct Node {
    val: i32,
    next: Option<Box<Node>>,
}

struct MyLinkedList {
    head: Node,
    len: usize,
}

impl MyLinkedList {
    fn new() -> Self {
        Self {
            head: Node { val: 0, next: None },
            len: 0,
        }
    }

    fn get(&self, index: i32) -> i32 {
        if index < 0 || index as usize >= self.len {
            return -1;
        }
        let mut curr = self.head.next.as_deref();
        for _ in 0..index {
            curr = curr.and_then(|node| node.next.as_deref());
        }
        curr.map_or(-1, |node| node.val)
    }

    fn add_at_head(&mut self, val: i32) {
        self.add_at_index(0, val);
    }

    fn add_at_tail(&mut self, val: i32) {
        self.add_at_index(self.len as i32, val);
    }

    fn add_at_index(&mut self, index: i32, val: i32) {
        if index < 0 || index as usize > self.len {
            return;
        }
        let mut prev = &mut self.head;
        for _ in 0..index {
            prev = prev.next.as_deref_mut().unwrap();
        }
        let new_node = Box::new(Node {
            val,
            next: prev.next.take(),
        });
        prev.next = Some(new_node);
        self.len += 1;
    }

    fn delete_at_index(&mut self, index: i32) {
        if index < 0 || index as usize >= self.len {
            return;
        }
        let mut prev = &mut self.head;
        for _ in 0..index {
            prev = prev.next.as_deref_mut().unwrap();
        }
        prev.next = prev.next.take().and_then(|node| node.next);
        self.len -= 1;
    }
}
