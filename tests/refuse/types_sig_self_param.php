<?php
class A { function m(self $x) {} }
class B extends A { function m(self $x) {} }
echo "ran\n";
