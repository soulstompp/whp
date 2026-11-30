<?php
// A throwable made inside the copy's `__clone` that clone() given properties calls: PHP's trace
// shows the call internal, under a frame of clone() with its arguments.
class E {
    public $p;
    public function __clone() {
        throw new Exception("c"); // refused here
    }
}
echo "before\n";
try {
    clone(new E, ['p' => 1]);
} catch (Exception $e) {
    echo $e->getTraceAsString(), "\n";
}
