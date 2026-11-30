<?php
// NAN cast to, or set to, each type: PHP 8.5 warns of every one but the float.
$nan = fdiv(0, 0);
function to_bool(bool $v) { var_dump($v); }
function to_string(string $v) { var_dump($v); }
to_bool($nan);
to_string($nan);
var_dump((int) $nan, (bool) $nan, (string) $nan, (float) $nan);
var_dump((array) $nan);
var_dump((object) $nan);
foreach (['null', 'bool', 'boolean', 'int', 'integer', 'float', 'double', 'string', 'array', 'object'] as $type) {
    $v = fdiv(0, 0);
    var_dump(settype($v, $type), $v);
}
$a = [fdiv(0, 0)];
var_dump((array) $a, (object) $a);
