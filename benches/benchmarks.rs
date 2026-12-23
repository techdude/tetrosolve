use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;
use tetrosolve::*;

/// Note, benchmarks should be run with the bench feature turned on so the public wrapper functions
/// are available:
/// cargo bench --features bench
pub fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("can_place_piece_R0", |b| {
        // This runs the can_place_piece function with R0 over a full 10x20 grid which is empty.
        // This is the worst case scenario, as it checks every cell.
        let puzzle_rows = 10;
        let puzzle_cols = 20;
        let piece = Polyomino::try_from('L').unwrap();
        let rotation = Rotation::R0;
        let rotation_rows = piece.rotated_rows(rotation);
        let rotation_cols = piece.rotated_cols(rotation);
        let grid = Grid::new(puzzle_rows, puzzle_cols, false);

        b.iter(|| {
            for row in 0..=(puzzle_rows-rotation_rows) {
                for col in 0..=(puzzle_cols-rotation_cols) {
                    let position = Placement { row, col, rotation };
                    black_box(_bench_can_place_piece(&grid, &piece, &position));
                }
            }
        })
    });

    c.bench_function("can_place_piece_R90", |b| {
        // This runs the can_place_piece function with R90 over a full 10x20 grid which is empty.
        // This is the worst case scenario, as it checks every cell.
        let puzzle_rows = 10;
        let puzzle_cols = 20;
        let piece = Polyomino::try_from('L').unwrap();
        let rotation = Rotation::R90;
        let rotation_rows = piece.rotated_rows(rotation);
        let rotation_cols = piece.rotated_cols(rotation);
        let grid = Grid::new(puzzle_rows, puzzle_cols, false);

        b.iter(|| {
            for row in 0..=(puzzle_rows-rotation_rows) {
                for col in 0..=(puzzle_cols-rotation_cols) {
                    let position = Placement { row, col, rotation };
                    black_box(_bench_can_place_piece(&grid, &piece, &position));
                }
            }
        })
    });

    c.bench_function("can_place_piece_R180", |b| {
        // This runs the can_place_piece function with R180 over a full 10x20 grid which is empty.
        // This is the worst case scenario, as it checks every cell.
        let puzzle_rows = 10;
        let puzzle_cols = 20;
        let piece = Polyomino::try_from('L').unwrap();
        let rotation = Rotation::R180;
        let rotation_rows = piece.rotated_rows(rotation);
        let rotation_cols = piece.rotated_cols(rotation);
        let grid = Grid::new(puzzle_rows, puzzle_cols, false);

        b.iter(|| {
            for row in 0..=(puzzle_rows-rotation_rows) {
                for col in 0..=(puzzle_cols-rotation_cols) {
                    let position = Placement { row, col, rotation };
                    black_box(_bench_can_place_piece(&grid, &piece, &position));
                }
            }
        })
    });

    c.bench_function("can_place_piece_R270", |b| {
        // This runs the can_place_piece function with R270 over a full 10x20 grid which is empty.
        // This is the worst case scenario, as it checks every cell.
        let puzzle_rows = 10;
        let puzzle_cols = 20;
        let piece = Polyomino::try_from('L').unwrap();
        let rotation = Rotation::R270;
        let rotation_rows = piece.rotated_rows(rotation);
        let rotation_cols = piece.rotated_cols(rotation);
        let grid = Grid::new(puzzle_rows, puzzle_cols, false);

        b.iter(|| {
            for row in 0..=(puzzle_rows-rotation_rows) {
                for col in 0..=(puzzle_cols-rotation_cols) {
                    let position = Placement { row, col, rotation };
                    black_box(_bench_can_place_piece(&grid, &piece, &position));
                }
            }
        })
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);