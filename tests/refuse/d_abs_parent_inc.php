<?php
echo "before\n";
include 'inc/d_abs_parent_inc.inc';
echo "middle\n";
class C extends A // refused here
{
}
echo "after\n";
