<?php
class A extends Exception {
    public function __construct() {
        $this->line = 0;
        $this->file = "";
    }
}
try {
    throw new A;
} catch (A $e) {
    var_dump($e->getFile(), $e->getLine());
}
throw new A;
