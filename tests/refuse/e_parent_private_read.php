<?php
class A { private $priv = 'a'; }
class B extends A { function read() { return $this->priv; } } // refused here
var_dump((new B)->read());
echo "after\n";
