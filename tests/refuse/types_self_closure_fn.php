<?php
class A { function m() { function inner(self $x) {} } } // refused here
echo "a\n";
