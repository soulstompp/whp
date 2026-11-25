<?php
abstract class A { abstract function f(); }
class B extends A { function f() { return parent::f(); } }
(new B)->f();
