<?php
echo "a\n";
class A { const B = 1; }
A::B = 2; // refused here
echo "b\n";
