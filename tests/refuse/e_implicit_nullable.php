<?php
class A {}
function f(A $a = null) { var_dump($a); } // refused here
f();
