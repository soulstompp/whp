<?php
echo "before\n";
abstract class A { abstract function m(); }
class C extends A { } // refused here
