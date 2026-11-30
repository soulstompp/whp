<?php
// A method named by 'C::m' from inside its object, kept with that object for the request's end.
class Test {
    function register() {
        register_shutdown_function('Test::method');
        register_shutdown_function([$this, 'hidden'], 'arg');
    }
    function method() {
        var_dump($this);
    }
    private function hidden($x) {
        echo "hidden $x ", get_class($this), "\n";
    }
}
(new Test)->register();
echo "end\n";
