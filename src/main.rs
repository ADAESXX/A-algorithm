//Nombre del archivo: main.rs
//Descprición del programa: 
    //encontrar la ruta más corta entre dos puntos dentro de una cuadrícula que representa un mapa. 
    //El programa simula un entorno compuesto por espacios libres y obstáculos, donde el algoritmo debe determinar el mejor camino posible desde una posición 
    //inicial hasta el objetivo.
//Autor: Abigail Escobar
//Fecha de creación: 23/05/2026
//Fecha de modificaciones 24-25 de mayo del 2026

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

// Representa una posición dentro del mapa
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
struct Position {
    x: i32,
    y: i32,
}

// Nodo utilizado por A*
#[derive(Copy, Clone, Eq, PartialEq)]
struct Node {
    position: Position,
    cost: i32,
    priority: i32,
}

// Implementación para ordenar nodos en BinaryHeap
impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other.priority.cmp(&self.priority)
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// Heurística Manhattan
fn heuristic(a: Position, b: Position) -> i32 {
    (a.x - b.x).abs() + (a.y - b.y).abs()
}

// Obtiene vecinos válidos
fn neighbors(pos: Position, grid: &Vec<Vec<i32>>) -> Vec<Position> {
    let directions = vec![
        (0, 1),
        (1, 0),
        (0, -1),
        (-1, 0),
    ];

    let mut result = Vec::new();

    for (dx, dy) in directions {
        let nx = pos.x + dx;
        let ny = pos.y + dy;

        if nx >= 0
            && ny >= 0
            && (nx as usize) < grid.len()
            && (ny as usize) < grid[0].len()
            && grid[nx as usize][ny as usize] == 0
        {
            result.push(Position { x: nx, y: ny });
        }
    }

    result
}

// Reconstruye la ruta encontrada
fn reconstruct_path(
    came_from: &HashMap<Position, Position>,
    mut current: Position,
) -> Vec<Position> {
    let mut path = vec![current];

    while let Some(prev) = came_from.get(&current) {
        current = *prev;
        path.push(current);
    }

    path.reverse();
    path
}

// Implementación principal de A*
fn a_star(
    grid: &Vec<Vec<i32>>,
    start: Position,
    goal: Position,
) -> Option<Vec<Position>> {

    // Caso borde: inicio o meta bloqueados
    if grid[start.x as usize][start.y as usize] == 1
        || grid[goal.x as usize][goal.y as usize] == 1
    {
        return None;
    }

    let mut open_set = BinaryHeap::new();
    open_set.push(Node {
        position: start,
        cost: 0,
        priority: heuristic(start, goal),
    });

    let mut came_from = HashMap::new();
    let mut cost_so_far = HashMap::new();

    cost_so_far.insert(start, 0);

    while let Some(current) = open_set.pop() {

        // Meta encontrada
        if current.position == goal {
            return Some(reconstruct_path(&came_from, goal));
        }

        for next in neighbors(current.position, grid) {

            let new_cost =
                cost_so_far[&current.position] + 1;

            if !cost_so_far.contains_key(&next)
                || new_cost < cost_so_far[&next]
            {
                cost_so_far.insert(next, new_cost);

                let priority =
                    new_cost + heuristic(next, goal);

                open_set.push(Node {
                    position: next,
                    cost: new_cost,
                    priority,
                });

                came_from.insert(next, current.position);
            }
        }
    }

    None
}

// Imprime la ruta
fn print_path(path: &Vec<Position>) {
    for p in path {
        println!("({}, {})", p.x, p.y);
    }
}

fn main() {

    // CASO 1: Ruta simple
    let grid1 = vec![
        vec![0, 0, 0],
        vec![0, 0, 0],
        vec![0, 0, 0],
    ];

    println!("CASO 1:");

    match a_star(
        &grid1,
        Position { x: 0, y: 0 },
        Position { x: 2, y: 2 },
    ) {
        Some(path) => print_path(&path),
        None => println!("No se encontró ruta"),
    }

    // CASO 2: Con obstáculos
    let grid2 = vec![
        vec![0, 1, 0],
        vec![0, 1, 0],
        vec![0, 0, 0],
    ];

    println!("\nCASO 2:");

    match a_star(
        &grid2,
        Position { x: 0, y: 0 },
        Position { x: 2, y: 2 },
    ) {
        Some(path) => print_path(&path),
        None => println!("No se encontró ruta"),
    }

    // CASO 3: Sin solución
    let grid3 = vec![
        vec![0, 1, 0],
        vec![1, 1, 0],
        vec![0, 1, 0],
    ];

    println!("\nCASO 3:");

    match a_star(
        &grid3,
        Position { x: 0, y: 0 },
        Position { x: 2, y: 2 },
    ) {
        Some(path) => print_path(&path),
        None => println!("No se encontró ruta"),
    }
}