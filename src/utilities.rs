use std::time::{SystemTime, UNIX_EPOCH};

use crate::constants::WIDTH;

/*
    these two helper functions make it easier to use x and y coordinates to manipulate the cells.  Just pass in the same x and y coordinates to each of these functions and you'll get the correct index for the flat Vec<Atom>/Vec<u8> for the simulation or the pixel_data, respectively.  The pattern looks like this:
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let index = get_sim_index(x, y)
            (your code here, using index)
        }
    }
*/
pub fn get_sim_index(x: u32, y: u32) -> usize {
    ((y + 1) * (WIDTH + 2) + (x + 1)) as usize
}

pub fn get_pixel_index(x: u32, y: u32) -> usize {
    ((y * WIDTH + x) * 4) as usize
}

// mark empty cell as filled
pub fn mark_filled_cell(sim_index: usize, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>) {
    // don't add if already filled
    if cell_to_vec_index[sim_index].is_some() {
        return;
    }
    
    // add to filled_indices and record position
    cell_to_vec_index[sim_index] = Some(filled_indices.len());
    filled_indices.push(sim_index);
}

// mark filled cell as empty
pub fn mark_empty_cell(sim_index: usize, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>) {
    // get position in filled_indices, skip operation if already empty
    let index = match cell_to_vec_index[sim_index] {
        Some(x) => x,
        None => return,
    };
    
    // remove using swap_remove
    filled_indices.swap_remove(index);
    cell_to_vec_index[sim_index] = None;
    
    // update the cell that got swapped in
    if index < filled_indices.len() {
        let swapped_sim_index = filled_indices[index];
        cell_to_vec_index[swapped_sim_index] = Some(index);
    }
}

// move a filled cell in the vec index
pub fn move_filled_cell(from: usize, to: usize, filled_indices: &mut Vec<usize>, cell_to_vec_index: &mut Vec<Option<usize>>) {
    mark_empty_cell(from, filled_indices, cell_to_vec_index);
    mark_filled_cell(to, filled_indices, cell_to_vec_index);
}

// add a cell to fast list
pub fn mark_fast_cell(sim_index: usize, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>) {
    // don't add if already fast
    if cell_to_vec_index_fast[sim_index].is_some() {
        return;
    }
    
    // add to filled_indices_fast and record position
    cell_to_vec_index_fast[sim_index] = Some(filled_indices_fast.len());
    filled_indices_fast.push(sim_index);
}

// remove cell from fast list
pub fn remove_fast_cell(sim_index: usize, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>) {
    // get position in filled_indices_fast, skip operation if already empty
    let index = match cell_to_vec_index_fast[sim_index] {
        Some(x) => x,
        None => return,
    };
    
    // remove using swap_remove
    filled_indices_fast.swap_remove(index);
    cell_to_vec_index_fast[sim_index] = None;
    
    // update the cell that got swapped in
    if index < filled_indices_fast.len() {
        let swapped_sim_index = filled_indices_fast[index];
        cell_to_vec_index_fast[swapped_sim_index] = Some(index);
    }
}

// swap a fast cell in the vec index
pub fn move_fast_cell(from: usize, to: usize, filled_indices_fast: &mut Vec<usize>, cell_to_vec_index_fast: &mut Vec<Option<usize>>) {
    remove_fast_cell(from, filled_indices_fast, cell_to_vec_index_fast);
    mark_fast_cell(to, filled_indices_fast, cell_to_vec_index_fast);
}

// get a random filled cell
pub fn get_random_filled_cell(filled_indices: &Vec<usize>) -> Option<usize> {
    if filled_indices.is_empty() {
        return None;
    }
    
    // time based random number generation and index generation
    let random_number = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos();
    let random_filled_index = (random_number as usize) % filled_indices.len();
    
    Some(filled_indices[random_filled_index])
}

// get a random fast cell
pub fn get_random_fast_cell(filled_indices_fast: &mut Vec<usize>) -> Option<usize> {
    if filled_indices_fast.is_empty() {
        return None;
    }
    
    // time based random number generation and index generation
    let random_number = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos();
    let random_fast_index = (random_number as usize) % filled_indices_fast.len();
    
    Some(filled_indices_fast[random_fast_index])
}

// check if a cell is filled
pub fn is_filled(sim_index: usize, cell_to_vec_index: &Vec<Option<usize>>) -> bool {
    cell_to_vec_index[sim_index].is_some()
}