<?php
echo "before\n";
class C extends P // refused here
{
}
include 'inc/d_class_parent_inc_later.inc';
echo "after\n";
