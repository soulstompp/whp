<?php
echo "before\n";
trait T1
{
    function hi() { return 1; }
}
trait T2
{
    function hi() { return 2; }
}
class C
{
    function a() {}
    use T1;
    use T2;
    function hi() { return 3; }
}
echo (new C)->hi(), "\n";
echo "after\n";
