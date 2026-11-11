<?php
// Eight elements, five removed, the pointer off the array: PHP moves the three left together
// before it adds the next, and the pointer is no longer where that one lands.
$a = [];
for ($i = 0; $i < 8; $i++) {
    $a[] = $i;
}
for ($i = 0; $i < 5; $i++) {
    unset($a[$i]);
}
end($a);
next($a);
$a[] = 'new';
echo count($a), "\n";
var_dump(current($a)); // refused here
