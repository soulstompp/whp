<?php
echo "before\n";
trait T
{
    function hi() {} // refused here
}
class P
{
    public function hi() {}
}
class C extends P
{
    use T { hi as protected; }
}
echo "after\n";
