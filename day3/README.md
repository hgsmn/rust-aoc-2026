# Problem 

We need to find the number of square in a map illustrated by "#". 

A square is represented by the sequence of 4 "#" separed by the same distance. 

Exemple : 

#...#
.....
.....
.....
#...#

So to find a square in a matrix, we need to find the position of each '#' in the matrix (i,j) and find solution that respect the square properties. 

Let's define s, the size of the square, and (k,t) the position of the top left corner of the square, we need to verify that it exist a 3 points that verify : 
- (k + s, t)
- (k, t + s)
- (k + s, t + s)

We find an optimization technics that fix the size according to the line first and search in the column next

For the part two, a square can be : 
..#..
.....
#...#
.....
..#..

In this case, we can find an equation that generalize the definition of a square, or just add rotated one. 
My first idea is to modelize square as repeated patterns. In the example above, the repeated pattern is "..#..". 
Or, it is not scalable because we need to try every pattern containing a # in the matrix. 
In this part, in one line, or one colum, there is only 1 "#" by line or column. So for a given pattern, we need to search the same pattern in the every other line. 

It is not optimal, we need to fix a pair of "#" et find if we can construct a square. We use hashset to avoid to count 4 time (due to symmetry). 