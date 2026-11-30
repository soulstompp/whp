<?php
class Base {
    private function __destruct() {
        echo __METHOD__ . "\n";
    }
}
class Derived extends Base {}
class P {
    protected function __destruct() {
        echo __METHOD__ . "\n";
    }
}
$obj = new Derived;
$p = new P;
echo "done\n";
