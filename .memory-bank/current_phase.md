I am on the first phase of development, which involves getting the "bare bones" sand game up and running with two elements: sand and water.  The key feature I want to implement in phase one is the ability to define elements and their rules in a JSON file, making for easy iteration by users who can simply edit it in their text editor of choice to define or alter the behavior of atoms in the simulation.  For this I will need to get the following parts of the code up and running:

1) read properly formatted rules JSON and extract atom definitions from it

2) create a game window (for now we will lock the window and the simulation size to 800x600)

3) create a GUI that shows every atom that was defined in the JSON and assigns them to a number

4) create input handling that selects the atom assigned to a pressed number, and creates the selected atom at the pixel when the user clicks

5) use the pixels crate to draw atoms (the matter layer) directly to the pixels in the window

6) write the engine that randomly selects atoms and resolves their rules, iterating through every filled atom once per frame

7) update the view of the game at the end of every frame