<?php
echo "before\n";
trait T1 { function hi() { return 1; } }
trait T2 { function hi() { return 2; } }
if (true) {
    class C // refused here
    {
        use T1, T2;
    }
}
echo "after\n";
