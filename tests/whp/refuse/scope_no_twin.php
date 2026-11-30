<?php
// The twin never required: whp does not know the file stock PHP would name.
use function Whp\{map, filter, take, array_map, array_filter};
class T {
    private function p($x) { return $x * 10; }
    function run() { return map([$this, 'p']); } // refused here
}
echo "before\n";
(new T)->run();
