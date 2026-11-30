<?php
// array_map() given an array of two members that names no class's method: refused at the
// call's line, never at line 0.
echo "a\n";
$r = array_map(
    [1, 2], // refused at line 5
    0
);
echo "end\n";
