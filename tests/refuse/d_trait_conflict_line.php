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
class C // refused here
{
    function a() {}
    use T1;
    use T2;
}
echo "after\n";
