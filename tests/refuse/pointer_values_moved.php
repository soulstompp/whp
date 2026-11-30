<?php
// A list whose last element was removed: PHP may hand it back from array_values as it is, with
// its pointer, or as a new list with the pointer on the first element.
$a = [1, 2, 3];
unset($a[2]);
end($a);
echo current($a), "\n";
$b = array_values($a); // refused here
var_dump(current($b));
