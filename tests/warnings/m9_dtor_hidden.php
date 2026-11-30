<?php
class T {
    private function __destruct() {
        echo "T gone\n";
    }
    static function mk() {
        $t = new T;
        unset($t);
        echo "in\n";
        return new T;
    }
}
class U {
    protected function __destruct() {
        echo "U gone\n";
    }
}
class V extends U {
    function kill($o) {
        unset($o);
        echo "killed\n";
    }
}
$x = T::mk();
try {
    $x = null;
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
$v = new V;
$v->kill(new U);
$o = new U;
unset($o);
echo "not reached\n";
