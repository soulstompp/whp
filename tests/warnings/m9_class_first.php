<?php
class K {
    static function m() {
        echo "m\n";
    }
}
try {
    $a::$b();
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    $n = "Nope";
    $n::$b();
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
try {
    $k = "K";
    $k::$b();
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
$m = "m";
$k::$m();
