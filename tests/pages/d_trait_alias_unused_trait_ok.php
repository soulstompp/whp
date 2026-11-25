<?php
echo "before\n";
trait T1 { function hi() { return 1; } }
trait T2 { function hi() { return 2; } }
class C
{
    use T1 { T1::hi as there; }
}
echo (new C)->there(), "\n";
echo "after\n";
