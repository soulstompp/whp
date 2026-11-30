<?php
// The merges count the elements they are given before they make room for any: 2^30 or more
// throws at once.
$a = range(1, 2 ** 20);
try {
    array_merge(...array_fill(0, 2 ** 12, $a));
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    array_merge(...array_fill(0, 2 ** 10, $a));
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    array_merge_recursive(...array_fill(0, 2 ** 10, $a));
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
$k = [];
for ($i = 0; $i < 2 ** 20; $i++) {
    $k["k$i"] = $i;
}
try {
    array_merge(...array_fill(0, 2 ** 10, $k));
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
echo "end\n";
