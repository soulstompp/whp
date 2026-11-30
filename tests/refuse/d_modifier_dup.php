<?php
echo "before\n";
class C
{
    public public function m() {} // refused here
}
echo "after\n";
