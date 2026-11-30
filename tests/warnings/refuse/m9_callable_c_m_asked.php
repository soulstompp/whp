<?php
class A {
    public static function who() {
    }
}
class B extends A {}
$f = ['B', 'A::who'];
try {
    $f();
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
var_dump(is_callable(['B', 'parent::who'])); // refused here
