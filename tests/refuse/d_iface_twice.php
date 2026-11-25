<?php
echo "before\n";
interface I {}
class C implements I, I // refused here
{
}
echo "after\n";
