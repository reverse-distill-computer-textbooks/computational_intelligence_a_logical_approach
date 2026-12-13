"""Iterative-deepening search in a finite 3x3 maze with unit-cost moves."""
from collections import deque


def neighbors(i):
    row, col = divmod(i, 3)
    for dr, dc in ((-1,0),(0,-1),(0,1),(1,0)):
        r, c = row+dr, col+dc
        if 0 <= r < 3 and 0 <= c < 3:
            yield r*3+c


def shortest(open_cells, start, goal):
    if not open_cells & (1 << start) or not open_cells & (1 << goal):
        return None

    def bounded(node, budget, path):
        if node == goal:
            return True
        if budget == 0:
            return False
        for nxt in neighbors(node):
            bit = 1 << nxt
            if bit & open_cells and not bit & path and bounded(nxt,budget-1,path|bit):
                return True
        return False

    for limit in range(open_cells.bit_count()):
        if bounded(start,limit,1 << start):
            return limit
    return None


def oracle(mask, start):
    # FIFO layers and coordinate distances, independent of depth-first control.
    d = {start:0} if mask >> start & 1 else {}
    q = deque(d)
    while q:
        u = q.popleft()
        for v in range(9):
            if mask >> v & 1 and v not in d and abs(u//3-v//3)+abs(u%3-v%3)==1:
                d[v] = d[u]+1
                q.append(v)
    return d


def check():
    count = 0
    for mask in range(512):
        for start in range(9):
            d = oracle(mask,start)
            for goal in range(9):
                assert shortest(mask,start,goal) == d.get(goal)
                count += 1
    return count


if __name__ == "__main__":
    print(f"maze/start/goal fixtures: {check()}")
    ring = 0b111101111
    print(f"ring shortest move count: {shortest(ring,0,8)}")
    print(f"middle cell is blocked: {shortest(ring,0,4) is None}")
