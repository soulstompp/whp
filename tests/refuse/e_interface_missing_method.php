<?php
echo "before\n";
interface I { function m(); }
class C implements I { } // refused here
