<?php
echo "before\n";
interface I
{
    function hi();
}
trait T
{
    function hi() {} // refused here
}
class C implements I
{
    use T { hi as private; }
}
echo "after\n";
