<?php
// A write through a string's offset into a property.
$str = "x";
foreach ([fn() => $str[0]->bar = "xyz", fn() => $str[0]->bar[1] = "bang", fn() => $str["1x"]->bar = 1,
          fn() => $str[1.5]->bar = 1, fn() => $str["a"]->bar = 1] as $f) {
    try { $f(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
}
function g() {
    $str = "x";
    try { $str[0]->bar += 1; } catch (Error $e) { echo $e->getMessage(), "\n"; }
    try { $str[0]->bar = &$b; } catch (Error $e) { echo $e->getMessage(), "\n"; }
    try { ++$str[0]->bar; } catch (Error $e) { echo $e->getMessage(), "\n"; }
    try { $str[0]->bar--; } catch (Error $e) { echo $e->getMessage(), "\n"; }
    try { unset($str[0]->bar); } catch (Error $e) { echo $e->getMessage(), "\n"; }
    try { unset($str["a"]->bar); } catch (Error $e) { echo $e->getMessage(), "\n"; }
    try { $str[0]->a->b = 1; } catch (Error $e) { echo $e->getMessage(), "\n"; }
}
g();
