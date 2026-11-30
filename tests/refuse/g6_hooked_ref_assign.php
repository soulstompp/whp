<?php
class Wpq
{
    public function __get($name)
    {
        return "got";
    }
}
function ret_assoc()
{
    return [1];
}
$w = new Wpq;
echo $w->x, "\n";
$w->interesting =& ret_assoc(); // refused here
echo "after\n";
