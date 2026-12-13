//! Iterative-deepening search in a finite 3x3 maze.
use std::collections::VecDeque;

fn bounded(node:usize, goal:usize, budget:u32, path:u16, open:u16) -> bool {
    if node==goal {return true;}
    if budget==0 {return false;}
    let (r,c)=((node/3) as isize,(node%3) as isize);
    for (dr,dc) in [(-1,0),(0,-1),(0,1),(1,0)] {
        let (nr,nc)=(r+dr,c+dc);
        if !(0..3).contains(&nr) || !(0..3).contains(&nc) {continue;}
        let nxt=(nr*3+nc) as usize;
        let bit=1<<nxt;
        if open&bit!=0 && path&bit==0 && bounded(nxt,goal,budget-1,path|bit,open) {
            return true;
        }
    }
    false
}

fn shortest(open:u16,start:usize,goal:usize)->Option<u32>{
    if open&(1<<start)==0 || open&(1<<goal)==0 {return None;}
    (0..open.count_ones()).find(|&k| bounded(start,goal,k,1<<start,open))
}

fn oracle(open:u16,start:usize)->[Option<u32>;9] {
    let mut d=[None;9];
    let mut q=VecDeque::new();
    if open>>start&1!=0 {
        d[start]=Some(0);
        q.push_back(start);
    }
    while let Some(u)=q.pop_front() {
        for v in 0..9 {
            if open>>v&1!=0 && d[v].is_none() && (u/3).abs_diff(v/3)+(u%3).abs_diff(v%3)==1 {
                d[v]=Some(d[u].unwrap()+1);
                q.push_back(v);
            }
        }
    }
    d
}

fn check()->usize{
    let mut count=0;
    for open in 0..512 { for start in 0..9 {
        let d=oracle(open,start);
        for (goal,&expected) in d.iter().enumerate() {
            assert_eq!(shortest(open,start,goal),expected);
            count+=1;
        }
    }}
    count
}

fn main(){
    println!("maze/start/goal fixtures: {}",check());
    let ring=0b111101111;
    println!("ring shortest move count: {}",shortest(ring,0,8).unwrap());
    println!("middle cell is blocked: {}",if shortest(ring,0,4).is_none() {"True"} else {"False"});
}

#[test]
fn exhaustive_grids() {assert_eq!(check(),41472);}
