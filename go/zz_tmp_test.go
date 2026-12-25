package platesshells_test

import (
	"fmt"
	"testing"

	platesshells "ricemath.com/plates-shells"
)

func TestZZ(t *testing.T) {
	p, _ := platesshells.NewPlate(12.0, 1.0, 0.3)
	v1, e1 := platesshells.AnnularUniformEdges(p, [2]platesshells.AnnularEdge{platesshells.AnnularClamped, platesshells.AnnularFree}, 1.0, 0.2, 1.0, 0.5)
	fmt.Printf("%.10g %v\n", v1, e1)
	v2, e2 := platesshells.AnnularRing(p, [2]platesshells.AnnularEdge{platesshells.AnnularClamped, platesshells.AnnularFree}, 1.0, 0.2, 1.0, 0.6, 0.5)
	fmt.Printf("%.10g %v\n", v2, e2)
	E := [2]platesshells.LevyEdge{platesshells.LevyEdgeClamped, platesshells.LevyEdgeFree}
	v3, e3 := platesshells.LevyEdgesUniform(p, E, [2]float64{2, 3}, 1, [2]float64{1, 0}, 21)
	fmt.Printf("%.10g %v\n", v3, e3)
	v4, _ := platesshells.LevyEdgesHydrostatic(p, E, [2]float64{2, 3}, [2]float64{1, 2}, [2]float64{1, 0}, 21)
	fmt.Printf("%.10g\n", v4)
	v5, _ := platesshells.LevyEdgesPoint(p, E, [2]float64{2, 3}, 1, [2]float64{1, 0.3}, [2]float64{1, 0}, 21)
	fmt.Printf("%.10g\n", v5)
	s, n, err := platesshells.SeriesSumST(200, 1e-4, func(k uint32) float64 { return 1 / float64(uint64(1)<<k) })
	fmt.Println(s, n, err)
	s, n, err = platesshells.SeriesSumAitken(200, 1e-4, func(k uint32) float64 { return 1 / float64(uint64(1)<<k) })
	fmt.Println(s, n, err)
}
