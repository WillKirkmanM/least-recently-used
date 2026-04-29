use std::collections::HashMap;
use std::hash::Hash;

/// Represents a node in our doubly linked list.
#[derive(Debug)]
struct Entry<K, V> {
    key: K,
    value: V,
    prev: Option<usize>,
    next: Option<usize>,
}

pub struct LruCache<K, V> {
    capacity: usize,
    // Maps a Key to its index in the `entries` Vec.
    map: HashMap<K, usize>,
    // The "arena" storing the actual data and links.
    entries: Vec<Entry<K, V>>,
    // Index of the most recently used item.
    head: Option<usize>,
    // Index of the least recently used item (eviction candidate).
    tail: Option<usize>,
}

impl<K: Clone + Eq + Hash, V> LruCache<K, V> {
    /// Creates a new LRU Cache with the specified capacity.
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "Capacity must be greater than 0");
        Self {
            capacity,
            map: HashMap::with_capacity(capacity),
            entries: Vec::with_capacity(capacity),
            head: None,
            tail: None,
        }
    }

    /// Retrieves a reference to the value associated with the key, 
    /// marking it as recently used.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        if let Some(&node_idx) = self.map.get(key) {
            // Move the accessed node to the head (most recently used)
            self.detach(node_idx);
            self.attach_head(node_idx);
            Some(&self.entries[node_idx].value)
        } else {
            None
        }
    }

    /// Inserts a key-value pair into the cache.
    pub fn put(&mut self, key: K, value: V) {
        if let Some(&node_idx) = self.map.get(&key) {
            // Key already exists, update the value and move to head
            self.entries[node_idx].value = value;
            self.detach(node_idx);
            self.attach_head(node_idx);
            return;
        }

        let node_idx = if self.map.len() < self.capacity {
            // We have room, so we append a new entry
            let idx = self.entries.len();
            self.entries.push(Entry {
                key: key.clone(),
                value,
                prev: None,
                next: None,
            });
            idx
        } else {
            // Cache is full, we must evict the tail (least recently used)
            let tail_idx = self.tail.expect("Tail must exist if cache is full");
            self.detach(tail_idx);
            
            // Remove the old key from the map
            let old_key = self.entries[tail_idx].key.clone();
            self.map.remove(&old_key);
            
            // Reuse the evicted node's index for the new entry
            self.entries[tail_idx] = Entry {
                key: key.clone(),
                value,
                prev: None,
                next: None,
            };
            tail_idx
        };

        // Add the new key to the map and attach the node at the head
        self.map.insert(key, node_idx);
        self.attach_head(node_idx);
    }

    /// Removes a node from its current position in the linked list.
    fn detach(&mut self, node_idx: usize) {
        let prev = self.entries[node_idx].prev;
        let next = self.entries[node_idx].next;

        if let Some(p) = prev {
            self.entries[p].next = next;
        } else {
            self.head = next;
        }

        if let Some(n) = next {
            self.entries[n].prev = prev;
        } else {
            self.tail = prev;
        }
    }

    /// Inserts a node at the head of the linked list.
    fn attach_head(&mut self, node_idx: usize) {
        self.entries[node_idx].prev = None;
        self.entries[node_idx].next = self.head;

        if let Some(h) = self.head {
            self.entries[h].prev = Some(node_idx);
        }
        self.head = Some(node_idx);

        if self.tail.is_none() {
            self.tail = Some(node_idx);
        }
    }
}

fn main() {
    let mut cache = LruCache::new(2);

    cache.put("A", 1);
    cache.put("B", 2);
    
    println!("Get A: {:?}", cache.get(&"A")); // Output: Some(1)
    
    // "B" becomes the least recently used since "A" was just accessed.
    // Adding "C" should evict "B".
    cache.put("C", 3);
    
    println!("Get B: {:?}", cache.get(&"B")); // Output: None (Evicted)
    println!("Get C: {:?}", cache.get(&"C")); // Output: Some(3)
    
    // Adding "D" should evict "A".
    cache.put("D", 4);
    
    println!("Get A: {:?}", cache.get(&"A")); // Output: None (Evicted)
    println!("Get C: {:?}", cache.get(&"C")); // Output: Some(3)
    println!("Get D: {:?}", cache.get(&"D")); // Output: Some(4)
}