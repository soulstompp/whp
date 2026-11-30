<?php
class T {
    private function __destruct() {
        echo "T gone\n";
    }
}
function f() {
    $t = new T;
    echo "made\n";
}
try {
    f();
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
