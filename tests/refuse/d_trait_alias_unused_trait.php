<?php
echo "before\n";
trait T1 { function hi() { return 1; } }
trait T2 { function hi() { return 2; } }
class C // refused here
{
    use T1 { T2::hi as there; }
}
echo "after\n";
