<?php
echo "a\n";
class A { public function m() { return 1; } }
echo new A->m(); // refused here
echo "b\n";
