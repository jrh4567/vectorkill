# Running notes

It'll probably be necessary to make Player and Enemy files, just to keep things organized- the Player file will hold all of the player's inventory and actions and whatnot, and the enemy file will hold all the different types of enemies.

Entity.rs should probably be replaced with seperate Player and Enemy files, and then an EntityManager file to handle the update queue.

The health bar label would probably look pretty cool in one of those 7-seg fonts.

The enemies should drop little gold coins or xp orbs or something to pick up

I want to have robokill-style dungeon-crawler-esque levels

(10/21/25) it would be cool to have n++ style levels, where the theme can always change, and the screen/level stays still and only the player moves. I don't know if this would be more or less cool than how i'm doing it now. 

## Collision Detection
There are a couple of options here. We've got the classic O(n^2) trivial solution, implementing quadtrees, or somehow making my own spacial partitioning thing using hashmaps.

What if each enemy/player kept a "hash" of every point inside themselves, and then if the point was close, the point was passed into a function that checked it
modified binary search
the target keeps track of what points are inside as a set of ranges. when a check point is passed in, it binary searches the ranges for x and y to see if the pt is within a range or a hole
