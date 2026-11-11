<?php
// A key removed from the middle of a list and written again while the pointer is off the array.
$a = [1, 2, 3];
unset($a[1]);
end($a);
next($a);
$a[1] = 'x';
echo implode(",", $a), "\n";
var_dump(key($a)); // refused here
