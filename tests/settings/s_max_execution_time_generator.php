<?php
class Kept { function __destruct() { echo "destructed\n"; } }
function spin() {
    yield 1;
    $n = 0;
    while (true) {
        $n++;
    }
}
echo "limit ", ini_get('max_execution_time'), "\n";
$kept = new Kept;
foreach (spin() as $v) {
    echo "got $v\n";
}
