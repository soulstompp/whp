<?php
// A method named through its class is no callable from a closure whose $this is of another class.
class C { public function i() {} }
class D {}
$f = Closure::bind(function (callable $c) { return "ok"; }, new D, C::class);
echo $f('C::i'), "\n";
