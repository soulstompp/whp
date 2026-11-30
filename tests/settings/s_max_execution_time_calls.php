<?php
class Kept { function __destruct() { echo "destructed\n"; } }
$kept = new Kept;
function spin() {
    $n = 0;
    while (true) {
        $n++;
    }
}
echo "limit ", ini_get('max_execution_time'), "\n";
try {
    spin();
} finally {
    echo "finally\n";
}
