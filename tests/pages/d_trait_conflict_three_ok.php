<?php
echo "before\n";
trait T1 { function hi() { return 1; } }
trait T2 { function hi() { return 2; } }
trait T3 { function hi() { return 3; } }
class C
{
    use T1, T2, T3 { T1::hi insteadof T2, T3; }
}
echo (new C)->hi(), "\n";
echo "after\n";
