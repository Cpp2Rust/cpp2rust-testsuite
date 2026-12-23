extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct Queue {
    #[offset(0)]
    #[byte_size(8)]
    pub elems: Ptr<u32>,
    #[offset(8)]
    pub front: usize,
    #[offset(16)]
    pub back: usize,
    #[offset(24)]
    pub capacity: usize,
}
impl Queue {
    pub fn enqueue(this: LvalueRef<Self>, mut elem: i32) {
        let this = this.as_pointer();
        if (this.with(|__s| __s.back) == this.with(|__s| __s.capacity)) {
            return;
        }
        elem!(
            this.with(|__s| __s.elems.clone()),
            field!(this, back).with_mut(|__v| __v.postfix_inc())
        )
        .write((elem as u32));
    }
    pub fn dequeue(this: LvalueRef<Self>) -> u32 {
        let this = this.as_pointer();
        if ({ Queue::empty(LvalueRef::bind(this.clone())) }) {
            return (-1_i32 as u32);
        }
        return (elem!(
            this.with(|__s| __s.elems.clone()),
            field!(this, front).with_mut(|__v| __v.postfix_inc())
        )
        .read());
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_pointer();
        return (this.with(|__s| __s.front) == this.with(|__s| __s.back));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct GraphNode {
    #[offset(0)]
    pub vertex: u32,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<GraphNode>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Graph {
    #[offset(0)]
    pub V: u32,
    #[offset(8)]
    #[byte_size(8)]
    pub adj: Ptr<Ptr<GraphNode>>,
}
impl Graph {
    pub fn push(this: LvalueRef<Self>, mut src: u32, mut dst: u32) {
        let this = this.as_pointer();
        elem!(this.with(|__s| __s.adj.clone()), src).write(Ptr::alloc(GraphNode {
            vertex: dst,
            next: (elem!(this.with(|__s| __s.adj.clone()), src).read()),
        }));
        elem!(this.with(|__s| __s.adj.clone()), dst).write(Ptr::alloc(GraphNode {
            vertex: src,
            next: (elem!(this.with(|__s| __s.adj.clone()), dst).read()),
        }));
    }
}
pub fn BFS_0(graph: LvalueRef<Const<Graph>>, mut start_vertex: u32) -> Ptr<u32> {
    let graph = graph.as_pointer();
    let Q: Value<Queue> = Rc::new(RefCell::new(Queue {
        elems: Ptr::alloc_array(
            (0..(graph.with(|__s| __s.V) as usize))
                .map(|_| 0_u32)
                .collect::<Box<[u32]>>(),
        ),
        front: 0_usize,
        back: 0_usize,
        capacity: (graph.with(|__s| __s.V) as usize),
    }));
    let mut visited: Ptr<bool> = Ptr::alloc_array(
        (0..(graph.with(|__s| __s.V) as usize))
            .map(|_| false)
            .collect::<Box<[bool]>>(),
    );
    let mut pred: Ptr<u32> = Ptr::alloc_array(
        (0..(graph.with(|__s| __s.V) as usize))
            .map(|_| 0_u32)
            .collect::<Box<[u32]>>(),
    );
    {
        let mut i: u32 = 0_u32;
        'loop_: while ({ i } < { graph.with(|__s| __s.V) }) {
            'for_body: {
                elem!(visited, i).write(false);
                elem!(pred, i).write(i);
            }
            i.prefix_inc();
        }
    }
    elem!(visited, start_vertex).write(true);
    ({ Queue::enqueue(LvalueRef::bind(Q.as_pointer()), (start_vertex as i32)) });
    'loop_: while !({ Queue::empty(LvalueRef::bind(Q.as_pointer())) }) {
        let mut current_vertex: i32 =
            (({ Queue::dequeue(LvalueRef::bind(Q.as_pointer())) }) as i32);
        {
            let mut head: Ptr<GraphNode> =
                (elem!(graph.with(|__s| __s.adj.clone()), current_vertex).read());
            'loop_: while !((head).is_null()) {
                'for_body: {
                    let mut adj_vertex: i32 = (head.with(|__s| __s.vertex) as i32);
                    if !(elem!(visited, adj_vertex).read()) {
                        elem!(visited, adj_vertex).write(true);
                        ({ Queue::enqueue(LvalueRef::bind(Q.as_pointer()), adj_vertex) });
                        elem!(pred, adj_vertex).write((current_vertex as u32));
                    }
                }
                head = head.with(|__s| __s.next.clone());
            }
        }
    }
    visited.delete();
    { (*Q.borrow()).elems.clone() }.delete();
    return pred;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut N: usize = 300_usize;
    let mut V: usize = (N).wrapping_mul(N);
    let graph: Value<Graph> = Rc::new(RefCell::new(Graph {
        V: (V as u32),
        adj: Ptr::alloc_array(
            (0..V)
                .map(|_| Ptr::<GraphNode>::null())
                .collect::<Box<[Ptr<GraphNode>]>>(),
        ),
    }));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < V) {
            'for_body: {
                elem!({ (*graph.borrow()).adj.clone() }, i).write(Ptr::<GraphNode>::null());
            }
            i.prefix_inc();
        }
    }
    {
        let mut r: u32 = 0_u32;
        'loop_: while ((r as usize) < N) {
            'for_body: {
                {
                    let mut c: u32 = 0_u32;
                    'loop_: while ((c as usize) < N) {
                        'for_body: {
                            let mut current: u32 = ((((r as usize).wrapping_mul(N))
                                .wrapping_add((c as usize)))
                                as u32);
                            {
                                let mut step: u32 = 1_u32;
                                'loop_: while (step <= 80_u32) {
                                    'for_body: {
                                        if ((((c).wrapping_add(step)) as usize) < N) {
                                            ({
                                                Graph::push(
                                                    LvalueRef::bind(graph.as_pointer()),
                                                    current,
                                                    ((((r as usize).wrapping_mul(N)).wrapping_add(
                                                        (((c).wrapping_add(step)) as usize),
                                                    ))
                                                        as u32),
                                                )
                                            });
                                        }
                                    }
                                    step.prefix_inc();
                                }
                            }
                            {
                                let mut step: u32 = 1_u32;
                                'loop_: while (step <= 80_u32) {
                                    'for_body: {
                                        if ((((r).wrapping_add(step)) as usize) < N) {
                                            ({
                                                Graph::push(
                                                    LvalueRef::bind(graph.as_pointer()),
                                                    current,
                                                    ((((((r).wrapping_add(step)) as usize)
                                                        .wrapping_mul(N))
                                                    .wrapping_add((c as usize)))
                                                        as u32),
                                                )
                                            });
                                        }
                                    }
                                    step.prefix_inc();
                                }
                            }
                        }
                        c.prefix_inc();
                    }
                }
            }
            r.prefix_inc();
        }
    }
    let mut pred: Ptr<u32> = ({ BFS_0(LvalueRef::bind(graph.as_pointer()), 0_u32) });
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < V) {
            'for_body: {
                let mut head: Ptr<GraphNode> = (elem!({ (*graph.borrow()).adj.clone() }, i).read());
                'loop_: while !((head).is_null()) {
                    let mut next: Ptr<GraphNode> = head.with(|__s| __s.next.clone());
                    head.delete();
                    head = (next).clone();
                }
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < V) {
            'for_body: {
                write!(libcc2rs::cout(), "{:} -> {:}\n", i, (elem!(pred, i).read()),);
            }
            i.prefix_inc();
        }
    }
    { (*graph.borrow()).adj.clone() }.delete();
    pred.delete();
    return 0;
}
pub fn __cpp2rust_init_globals() {}
