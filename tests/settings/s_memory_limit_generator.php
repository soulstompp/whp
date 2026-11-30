<?php
class Kept { function __destruct() { echo "destructed\n"; } }
function big($n) {
    $kept = new Kept;
    yield 1;
    try {
        yield str_repeat('x', $n);
    } finally {
        echo "finally\n";
    }
}
function drive($g) {
    foreach ($g as $v) {
        echo strlen($v), "\n";
    }
}
echo "before\n";
drive(big(40 * 1024 * 1024));
echo "after\n";
