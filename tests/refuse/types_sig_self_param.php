<?php
class A { function m(self $x) {} }
class B extends A { function m(self $x) {} } // refused here
echo "ran\n";
