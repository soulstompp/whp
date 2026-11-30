<?php
// A shutdown function named by self, parent or static, which PHP deprecates where it is
// registered: refused at its registration's line, never at line 0.
class A {
    static function f() { echo "A::f\n"; }
    static function go() {
        echo "go\n";
        register_shutdown_function(
            'self::f' // refused at line 8
        );
    }
}
A::go();
echo "end\n";
