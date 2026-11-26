<?php
echo "  in_fn: [", __NAMESPACE__, "] local=", $local ?? 'unset', "\n";
function from_inside() { return __FUNCTION__; }
