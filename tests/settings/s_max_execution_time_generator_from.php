<?php
function inner() {
    yield 1;
    while (true) {
    }
}
function outer() {
    yield from inner();
}
echo "limit ", ini_get('max_execution_time'), "\n";
$g = outer();
foreach ($g as $k => $v) {
    echo "$k $v\n";
}
