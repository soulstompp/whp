<?php
echo "before\n";
interface I
{
    function hi();
}
trait T
{
    function hi() {}
}
class C implements I
{
    use T { hi as private h2; }
}
echo "after\n";
