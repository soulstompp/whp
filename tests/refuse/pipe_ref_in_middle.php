<?php $a = [3, 1, 2]; echo "a\n"; echo $a |> (fn($x) => $x) |> array_pop(...), "\n"; echo json_encode($a), "\n"; // refused here
