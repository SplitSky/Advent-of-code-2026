this is a circular list problem. The robot navigates around the circular linked list while measuring the length of the journey.

The linked list is: r, o, y, g, b, v and then r again etc.
What needs to be implemented for this?
1. circular linked list and navigation mechanic.
2. Traverse distance 1 unit function and append total distance
3. Move the robot to a given colour -> while loop until it's found. then append to total distance

Linked list needs the following functions:
1. move to next item
2. list of items stored as vector
3. max length for overflow calculation

# part 2
The part 2 is basically using the circular queue the other way. You need to re-order the tiles available to optimise for maximum journey length. That it sonde using the backwards distance.

The tiles are popped from the list until none are left.

The distance from the current tile to the next most optimal tile is give by travelling backwards in the circular linked list
