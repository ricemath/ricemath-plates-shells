# Methods: uncertain

## Measured

**Definition.** `Measured` holds a nominal `value` and a standard deviation `std_dev`, in the same unit. `Measured::new` rejects a standard deviation that is not finite or is negative (`BadStdDev`). `Measured::exact` sets `std_dev = 0`. The accessors `value` and `std_dev` return the stored numbers and calculate nothing.
