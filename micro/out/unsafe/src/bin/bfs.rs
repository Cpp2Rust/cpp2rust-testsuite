#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Queue {
    pub elems: *mut u32,
    pub front: usize,
    pub back: usize,
    pub capacity: usize,
}
impl Queue {
    pub unsafe fn enqueue(this: LvalueRef<Self>, mut elem: i32) {
        let this = (this.as_ptr() as *mut Queue);
        if (((*this).back) == ((*this).capacity)) {
            return;
        }
        (*(*this).elems.offset(((*this).back.postfix_inc()) as isize)) = (elem as u32);
    }
    pub unsafe fn dequeue(this: LvalueRef<Self>) -> u32 {
        let this = (this.as_ptr() as *mut Queue);
        if Queue::empty(LvalueRef::bind((this).cast_const())) {
            return (-1_i32 as u32);
        }
        return (*(*this).elems.offset(((*this).front.postfix_inc()) as isize));
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const Queue);
        return (((*this).front) == ((*this).back));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct GraphNode {
    pub vertex: u32,
    pub next: *mut GraphNode,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Graph {
    pub V: u32,
    pub adj: *mut *mut GraphNode,
}
impl Graph {
    pub unsafe fn push(this: LvalueRef<Self>, mut src: u32, mut dst: u32) {
        let this = (this.as_ptr() as *mut Graph);
        (*(*this).adj.offset((src) as isize)) = (Box::leak(Box::new(GraphNode {
            vertex: dst,
            next: (*(*this).adj.offset((src) as isize)),
        })) as *mut GraphNode);
        (*(*this).adj.offset((dst) as isize)) = (Box::leak(Box::new(GraphNode {
            vertex: src,
            next: (*(*this).adj.offset((dst) as isize)),
        })) as *mut GraphNode);
    }
}
pub unsafe fn BFS_0(graph: LvalueRef<Const<Graph>>, mut start_vertex: u32) -> *mut u32 {
    let graph = (graph.as_ptr() as *const Graph);
    let mut Q: Queue = Queue {
        elems: Box::leak(
            (0..((*graph).V as usize))
                .map(|_| 0_u32)
                .collect::<Box<[u32]>>(),
        )
        .as_mut_ptr(),
        front: 0_usize,
        back: 0_usize,
        capacity: ((*graph).V as usize),
    };
    let mut visited: *mut bool = Box::leak(
        (0..((*graph).V as usize))
            .map(|_| false)
            .collect::<Box<[bool]>>(),
    )
    .as_mut_ptr();
    let mut pred: *mut u32 = Box::leak(
        (0..((*graph).V as usize))
            .map(|_| 0_u32)
            .collect::<Box<[u32]>>(),
    )
    .as_mut_ptr();
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < ((*graph).V)) {
            'for_body: {
                (*visited.offset((i) as isize)) = false;
                (*pred.offset((i) as isize)) = i;
            }
            i.prefix_inc();
        }
    }
    (*visited.offset((start_vertex) as isize)) = true;
    Queue::enqueue(LvalueRef::bind(&raw mut Q), (start_vertex as i32));
    'loop_: while !(Queue::empty(LvalueRef::bind(&raw const Q))) {
        let mut current_vertex: i32 = (Queue::dequeue(LvalueRef::bind(&raw mut Q)) as i32);
        {
            let mut head: *mut GraphNode = (*(*graph).adj.offset((current_vertex) as isize));
            'loop_: while !((head).is_null()) {
                'for_body: {
                    let mut adj_vertex: i32 = ((*head).vertex as i32);
                    if !(*visited.offset((adj_vertex) as isize)) {
                        (*visited.offset((adj_vertex) as isize)) = true;
                        Queue::enqueue(LvalueRef::bind(&raw mut Q), adj_vertex);
                        (*pred.offset((adj_vertex) as isize)) = (current_vertex as u32);
                    }
                }
                head = (*head).next;
            }
        }
    }
    {
        let __p = visited;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<bool>(),
            )))
        }
    };
    {
        let __p = Q.elems;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<u32>(),
            )))
        }
    };
    return pred;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let N: usize = 300_usize;
    let V: usize = (N).wrapping_mul(N);
    let mut graph: Graph = Graph {
        V: (V as u32),
        adj: Box::leak(
            (0..V)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut GraphNode]>>(),
        )
        .as_mut_ptr(),
    };
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (V)) {
            'for_body: {
                (*graph.adj.offset((i) as isize)) = std::ptr::null_mut();
            }
            i.prefix_inc();
        }
    }
    {
        let mut r: u32 = 0_u32;
        'loop_: while ((r as usize) < (N)) {
            'for_body: {
                {
                    let mut c: u32 = 0_u32;
                    'loop_: while ((c as usize) < (N)) {
                        'for_body: {
                            let mut current: u32 = ((((r as usize).wrapping_mul(N))
                                .wrapping_add((c as usize)))
                                as u32);
                            {
                                let mut step: u32 = 1_u32;
                                'loop_: while ((step) <= (80_u32)) {
                                    'for_body: {
                                        if ((((c).wrapping_add(step)) as usize) < (N)) {
                                            Graph::push(
                                                LvalueRef::bind(&raw mut graph),
                                                current,
                                                ((((r as usize).wrapping_mul(N)).wrapping_add(
                                                    (((c).wrapping_add(step)) as usize),
                                                ))
                                                    as u32),
                                            );
                                        }
                                    }
                                    step.prefix_inc();
                                }
                            }
                            {
                                let mut step: u32 = 1_u32;
                                'loop_: while ((step) <= (80_u32)) {
                                    'for_body: {
                                        if ((((r).wrapping_add(step)) as usize) < (N)) {
                                            Graph::push(
                                                LvalueRef::bind(&raw mut graph),
                                                current,
                                                ((((((r).wrapping_add(step)) as usize)
                                                    .wrapping_mul(N))
                                                .wrapping_add((c as usize)))
                                                    as u32),
                                            );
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
    let mut pred: *mut u32 = BFS_0(LvalueRef::bind(&graph), 0_u32);
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (V)) {
            'for_body: {
                let mut head: *mut GraphNode = (*graph.adj.offset((i) as isize));
                'loop_: while !((head).is_null()) {
                    let mut next: *mut GraphNode = (*head).next;
                    {
                        let __p = head;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    head = next;
                }
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (V)) {
            'for_body: {
                write!(
                    (*libcc2rs::cout_unsafe()),
                    "{:} -> {:}\n",
                    i,
                    (*pred.offset((i) as isize)),
                );
            }
            i.prefix_inc();
        }
    }
    {
        let __p = graph.adj;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<*mut GraphNode>(),
            )))
        }
    };
    {
        let __p = pred;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<u32>(),
            )))
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
