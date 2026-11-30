<?php
class Kept { function __destruct() { echo "destructed\n"; } }
$kept = new Kept;
function inner($n) { return str_repeat('x', $n); }
function outer($n) { $r = inner($n); return $r; }
echo "before\n";
try {
    $s = outer(40 * 1024 * 1024);
} finally {
    echo "finally\n";
}
echo "after\n";
