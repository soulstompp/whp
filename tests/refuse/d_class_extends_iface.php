<?php
echo "before\n";
interface I {}
class C extends I // refused here
{
}
echo "after\n";
