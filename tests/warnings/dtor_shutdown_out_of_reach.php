<?php
// At the request's end, with no code running, a destructor out of reach is not called: PHP warns
// that it ignored it, in no file, the object's own class named, the variables walked from the
// last back.
class Base { private function __destruct() { echo __METHOD__, "\n"; } }
class Derived extends Base {}
class Prot { protected function __destruct() { echo __METHOD__, "\n"; } }
class Pub { public function __destruct() { echo __METHOD__, "\n"; } }
$obj = new Derived;
$prot = new Prot;
$pub = new Pub;
$kept = [new Prot];
echo "end\n";
