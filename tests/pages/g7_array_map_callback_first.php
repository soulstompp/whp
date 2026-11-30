<?php
// array_map's callable is checked before its array.
foreach ([fn() => array_map("nope", 0), fn() => array_map("nope", [1]), fn() => array_map(null, 0),
          fn() => array_map("strlen", 0), fn() => array_map("nope", [1], 0), fn() => array_map("strlen", [1], 0),
          fn() => array_map(5, 0)] as $f) {
    try { var_dump($f()); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
}
