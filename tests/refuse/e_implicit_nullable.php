<?php
class A {}
function f(A $a = null) { var_dump($a); }
f();
