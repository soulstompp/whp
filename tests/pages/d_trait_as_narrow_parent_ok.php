<?php
echo "before\n";
trait T
{
    function hi() {}
}
class P
{
    public function hi() {}
}
class C extends P
{
    use T { hi as public; }
}
echo "after\n";
