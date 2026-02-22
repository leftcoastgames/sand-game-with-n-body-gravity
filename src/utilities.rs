use std::cell::Cell;

use crate::constants::WIDTH;
use crate::simulation::GravitonData;

/*
    These helper functions make it easier to use x and y coordinates to manipulate the cells.
    Just pass in the same x and y coordinates to each of these functions and you'll get the 
    correct index for the flat Vec<Atom>/Vec<u8> for the simulation or the pixel_data, 
    respectively. The pattern looks like this:
    
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let index = get_sim_index(x, y)
            (your code here, using index)
        }
    }
    
    Note: get_sim_index adds a 1-cell border offset to account for the void border around
    the simulation, while get_pixel_index does not (since the pixel buffer has no border).
*/

/// Converts x,y grid coordinates to simulation array index
/// Accounts for the 1-cell void border around the simulation
pub fn get_sim_index(x: u32, y: u32) -> usize {
    ((y + 1) * (WIDTH + 2) + (x + 1)) as usize
}

/// Converts x,y pixel coordinates to pixel buffer index
/// Returns index in the RGBA buffer (4 bytes per pixel)
pub fn get_pixel_index(x: u32, y: u32) -> usize {
    ((y * (WIDTH + 50) + x) * 4) as usize
}

// ============================================================================
// FILLED CELL TRACKING - Regular atoms
// ============================================================================
// These functions maintain an efficient tracking system for filled cells.
// The filled_indices vector stores simulation indices of all filled cells,
// and cell_to_vec_index provides O(1) lookup to check if a cell is filled.
//
// This design allows:
// - O(1) lookup to check if a cell is filled
// - O(1) removal using swap_remove (efficient for random access)
// - Random selection from filled cells for rule processing
//
// The swap_remove operation is O(1) because it swaps the element to remove
// with the last element, then pops the last element. We then update the
// swapped element's position in cell_to_vec_index.

/// Marks an empty cell as filled (adds to tracking system)
/// Does nothing if the cell is already filled
pub fn mark_filled_cell(sim_index: usize, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>) {
    // don't add if already filled
    if cell_to_vec_index[sim_index].is_some() {
        return;
    }
    
    // add to filled_indices and record position
    cell_to_vec_index[sim_index] = Some(filled_indices.len());
    filled_indices.push(sim_index);
}

/// Marks a filled cell as empty (removes from tracking system)
/// Does nothing if the cell is already empty
pub fn mark_empty_cell(sim_index: usize, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>) {
    // get position in filled_indices, skip operation if already empty
    let index = match cell_to_vec_index[sim_index] {
        Some(x) => x,
        None => return,
    };
    
    // remove using swap_remove (O(1) operation)
    filled_indices.swap_remove(index);
    cell_to_vec_index[sim_index] = None;
    
    // update the cell that got swapped in (it now has a new position)
    if index < filled_indices.len() {
        let swapped_sim_index = filled_indices[index];
        cell_to_vec_index[swapped_sim_index] = Some(index);
    }
}

/// Moves a filled cell from one position to another in the tracking system
/// This is used when atoms move during simulation updates
pub fn move_filled_cell(from: usize, to: usize, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>) {
    mark_empty_cell(from, filled_indices, cell_to_vec_index);
    mark_filled_cell(to, filled_indices, cell_to_vec_index);
}

// ============================================================================
// FAST CELL TRACKING - High-frequency atoms (like flowing water)
// ============================================================================
// These functions mirror the filled cell tracking system but are for atoms
// that need extra processing passes per frame (typically liquids).
//
// Fast atoms get 4x more rule evaluations per frame than regular atoms,
// making them flow and spread more quickly.

/// Adds a cell to the fast tracking list
/// Does nothing if the cell is already tracked as fast
pub fn mark_fast_cell(sim_index: usize, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>) {
    // don't add if already fast
    if cell_to_vec_index_fast[sim_index].is_some() {
        return;
    }
    
    // add to filled_indices_fast and record position
    cell_to_vec_index_fast[sim_index] = Some(filled_indices_fast.len());
    filled_indices_fast.push(sim_index);
}

/// Removes a cell from the fast tracking list
/// Does nothing if the cell is not in the fast list
pub fn remove_fast_cell(sim_index: usize, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>) {
    // get position in filled_indices_fast, skip operation if already empty
    let index = match cell_to_vec_index_fast[sim_index] {
        Some(x) => x,
        None => return,
    };
    
    // remove using swap_remove (O(1) operation)
    filled_indices_fast.swap_remove(index);
    cell_to_vec_index_fast[sim_index] = None;
    
    // update the cell that got swapped in (it now has a new position)
    if index < filled_indices_fast.len() {
        let swapped_sim_index = filled_indices_fast[index];
        cell_to_vec_index_fast[swapped_sim_index] = Some(index);
    }
}

/// Moves a fast cell from one position to another in the tracking system
pub fn move_fast_cell(from: usize, to: usize, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>) {
    remove_fast_cell(from, filled_indices_fast, cell_to_vec_index_fast);
    mark_fast_cell(to, filled_indices_fast, cell_to_vec_index_fast);
}

// ============================================================================
// RANDOM CELL SELECTION
// ============================================================================
// These functions provide random selection from filled cells for rule processing.
// They use SystemTime for randomness, which is simple and requires no external
// RNG dependencies. While not cryptographically secure, it's adequate for
// game-like simulations where determinism is not required.

/// Gets a random filled cell index for rule processing
/// Returns None if there are no filled cells
pub fn get_random_filled_cell(filled_indices: &Vec<usize>) -> Option<usize> {
    if filled_indices.is_empty() {
        return None;
    }
    
    // XOR shift random number generation and index generation
    let random_number = fast_random_u32();
    let random_filled_index = (random_number as usize) % filled_indices.len();
    
    Some(filled_indices[random_filled_index])
}

/// Gets a random fast cell index for rule processing
/// Returns None if there are no fast cells
pub fn get_random_fast_cell(filled_indices_fast: &Vec<usize>) -> Option<usize> {
    if filled_indices_fast.is_empty() {
        return None;
    }
    
    // XOR shift random number generation and index generation
    let random_number = fast_random_u32();
    let random_fast_index = (random_number as usize) % filled_indices_fast.len();
    
    Some(filled_indices_fast[random_fast_index])
}

/// Checks if a cell is currently filled (tracked in the filled_indices system)
pub fn is_filled(sim_index: usize, cell_to_vec_index: &Vec<Option<usize>>) -> bool {
    cell_to_vec_index[sim_index].is_some()
}

/// Check for a graviton on the spacetime layer
pub fn has_graviton(sim_index: usize, spacetime_vec_index: &Vec<Option<usize>>) -> bool {
    spacetime_vec_index[sim_index].is_some()
}

thread_local! {
    static RNG: Cell<u64> = Cell::new(0x123456789ABCDEF);
}

pub fn fast_random_u32() -> u32 {
    let mut x = RNG.get();
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    RNG.set(x);
    x as u32
}

pub fn fast_random_range(n: u32) -> u32 {
    (fast_random_u32() as u64 * n as u64 >> 32) as u32
}

/// Marks an empty cell as filled (adds to tracking system)
/// Operates on the spacetime layer, NOT the matter layer
pub fn mark_spacetime_cell(spacetime_index: usize, spacetime_indices: &mut Vec<usize>, spacetime_vec_index: &mut Vec<Option<usize>>, spacetime_data: &mut Vec<GravitonData>) {
    // don't add if already filled
    if spacetime_vec_index[spacetime_index].is_some() {
        return;
    }

    // add to filled_indices and record position
    spacetime_vec_index[spacetime_index] = Some(spacetime_indices.len());
    spacetime_indices.push(spacetime_index);

    // record default magnitude and direction
    spacetime_data.push(GravitonData { magnitude: 100, direction: None })
}

/// Marks a filled cell as empty (removes from tracking system)
/// Operates on the spacetime layer, NOT the matter layer
pub fn remove_spacetime_cell(spacetime_index: usize, spacetime_indices: &mut Vec<usize>, spacetime_vec_index: &mut Vec<Option<usize>>, spacetime_data: &mut Vec<GravitonData>) {
    // get position in filled_indices, skip operation if already empty
    let index = match spacetime_vec_index[spacetime_index] {
        Some(x) => x,
        None => return,
    };
    
    // remove using swap_remove (O(1) operation)
    spacetime_indices.swap_remove(index);
    spacetime_vec_index[spacetime_index] = None;

    // remove associated spacetime data using swap_remove
    spacetime_data.swap_remove(index);
    
    // update the cell that got swapped in (it now has a new position)
    // spacetime_indices and _data both use identical indices,
    // so this should now point to the correct location in both
    if index < spacetime_indices.len() {
        let swapped_spacetime_index = spacetime_indices[index];
        spacetime_vec_index[swapped_spacetime_index] = Some(index);
    }
}

/// Moves a filled cell from one position to another in the tracking system
/// Operates on the spacetime layer, NOT the matter layer
pub fn move_spacetime_cell(from: usize, to: usize, spacetime_indices: &mut Vec<usize>, spacetime_vec_index: &mut Vec<Option<usize>>, spacetime_data: &mut Vec<GravitonData>) {
    mark_spacetime_cell(from, spacetime_indices, spacetime_vec_index, spacetime_data);
    remove_spacetime_cell(to, spacetime_indices, spacetime_vec_index, spacetime_data);
}

/// Get a random filled cell from the spacetime layer
pub fn get_random_spacetime_cell(spacetime_indices: &Vec<usize>) -> Option<usize> {
    if spacetime_indices.is_empty() {
        return None;
    }
    
    // XOR shift random number generation and index generation
    let random_number = fast_random_u32();
    let random_spacetime_index = (random_number as usize) % spacetime_indices.len();
    
    Some(spacetime_indices[random_spacetime_index])
}

/*
    Helpers for directional calculations
*/

// Get dx component from simulation/spacetime indices
pub fn direction_to_dx(from: usize, to: usize) -> i16 {
    let from_x = from as i16 % (WIDTH + 2) as i16;
    let to_x = to as i16 % (WIDTH + 2) as i16;
    (to_x - from_x).signum()
}

// Get dy component from simulation/spacetime indices  
pub fn direction_to_dy(from: usize, to: usize) -> i16 {
    let from_y = from as i16 / (WIDTH + 2) as i16;
    let to_y = to as i16 / (WIDTH + 2) as i16;
    (to_y - from_y).signum()
}

// Convert dx, dy to direction code (1-8)
pub fn vector_to_direction(dx: i16, dy: i16) -> Option<u8> {
    match (dx, dy) {
        (0, 1) => Some(0),   // South
        (-1, 1) => Some(1),  // Southwest
        (-1, 0) => Some(2),  // West
        (-1, -1) => Some(3), // Northwest
        (0, -1) => Some(4),  // North
        (1, -1) => Some(5),  // Northeast
        (1, 0) => Some(6),  // East
        (1, 1) => Some(7),   // Southeast
        _ => None,           // Vectors cancelled out (or invalid)
    }
}