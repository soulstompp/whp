<?php
echo "a\n";
class C
{
    public function f(
        #[\SensitiveParameter] $secret // refused here
    ) {
        return strlen($secret);
    }
}
echo (new C)->f("xyz"), "\n";
