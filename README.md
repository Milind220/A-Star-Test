# Pathfinder Test

## Overview

This repo is about 3.5 hours of experimentation with the A* algorithm on the flight from Hong Kong to Phuket.
I'm going to be creating an autorouter soon (ideally an excellent one), and while I won't handwrite that one, I do enjoy the occasional bit of code handicraft :) 

3.5 hours. I've never implemented A* before. I've got some pseudocode written out based on some videos I watched online, and also some HINTS from Claude in case I get stuck. Hoping not to have to look at them.

Should be exciting.

## Write-along Notes
> just some thoughts as I write the code.

### 1. Getting the map and basic grid setup
I just ran the macroquad setup example as is, and it works. I don't like that it describes the grid dimensions as a multiple of the node dimensions.
I will change that to be a fixed size grid, with a variable controlling node dimensions (radius? or side length since it's a square?).
Since I would like to be able to play around with how the node size affects the routing results.

