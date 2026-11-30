<?php
class A { function m(): mixed { return 1; } }
class B extends A { function m(): void {} } // refused here
echo "ran\n";
