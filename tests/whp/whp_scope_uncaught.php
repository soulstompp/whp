<?php
// A private method handed to Whp\array_map() over a generator: the twin's array_map() call throws,
// uncaught.
require_once __DIR__ . '/../../php/whp.php';
use function Whp\{map, array_map};
class T {
    private function p($x) { return $x * 10; }
    function run() { return array_map([$this, 'p'], (function () { yield 1; })()); }
}
echo "before\n";
(new T)->run();
