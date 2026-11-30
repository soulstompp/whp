<?php
echo "before\n";
class A { const C = 1; }
var_dump(new A::C);
