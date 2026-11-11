<?php
// A function's array, its pointer off it, kept in a global as well, then written to.
function f()
{
    global $g;
    $x = [1, 2];
    end($x);
    next($x);
    $g = $x;
    $x[] = 3;
    return next($x); // refused here
}
echo "a\n";
var_dump(f());
