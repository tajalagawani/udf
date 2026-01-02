import axios from 'axios';
import fs from 'fs';
import path from 'path';

interface TestResult {
  testName: string;
  polygon: number[][];
  area: number;
  executionTime: number;
  configurationsEvaluated: number;
  far: number;
  scr: number;
  totalUnits: number;
  efficiency: number;
  success: boolean;
  error?: string;
  expectedFailure?: boolean;  // For tests that SHOULD fail (invalid inputs)
}

class UrbanOptimizerStressTest {
  private baseUrl = 'http://localhost:3000/api/v1/optimize';
  private results: TestResult[] = [];

  // ============= TEST SCENARIOS =============

  // 1. SIZE STRESS TESTS - From tiny to massive
  async testSizeVariations() {
    console.log('\n🔬 SIZE VARIATION TESTS');
    
    const sizes = [
      { name: 'Tiny (500m²)', polygon: this.createRectangle(20, 25) },
      { name: 'Small (1,000m²)', polygon: this.createRectangle(40, 25) },
      { name: 'Medium (5,000m²)', polygon: this.createRectangle(100, 50) },
      { name: 'Large (10,000m²)', polygon: this.createRectangle(100, 100) },
      { name: 'XL (25,000m²)', polygon: this.createRectangle(250, 100) },
      { name: 'XXL (50,000m²)', polygon: this.createRectangle(250, 200) },
      { name: 'Massive (100,000m²)', polygon: this.createRectangle(400, 250) },
    ];

    for (const size of sizes) {
      await this.runTest(size.name, size.polygon);
    }
  }

  // 2. SHAPE COMPLEXITY TESTS
  async testShapeComplexity() {
    console.log('\n🔺 SHAPE COMPLEXITY TESTS');
    
    const shapes = [
      { name: 'Square', polygon: this.createRectangle(80, 80) },
      { name: 'Rectangle 1:2', polygon: this.createRectangle(100, 50) },
      { name: 'Rectangle 1:4', polygon: this.createRectangle(160, 40) },
      { name: 'L-Shape', polygon: this.createLShape(80, 60, 40, 30) },
      { name: 'U-Shape', polygon: this.createUShape(100, 80, 30) },
      { name: 'Triangle', polygon: this.createTriangle(100) },
      { name: 'Pentagon', polygon: this.createRegularPolygon(5, 50) },
      { name: 'Irregular', polygon: this.createIrregular() },
      { name: 'Narrow Strip', polygon: this.createRectangle(200, 15) },
    ];

    for (const shape of shapes) {
      await this.runTest(shape.name, shape.polygon);
    }
  }

  // 3. CONSTRAINT VARIATION TESTS
  async testConstraintVariations() {
    console.log('\n⚙️ CONSTRAINT VARIATION TESTS');
    
    const polygon = this.createRectangle(100, 80);
    
    const constraints = [
      { 
        name: 'Low Density (FAR 2.0)', 
        zoning: { maxFAR: 2.0, maxSCR: 0.4, maxHeight: 15, maxFloors: 5 }
      },
      { 
        name: 'Medium Density (FAR 4.5)', 
        zoning: { maxFAR: 4.5, maxSCR: 0.65, maxHeight: 30, maxFloors: 10 }
      },
      { 
        name: 'High Density (FAR 8.0)', 
        zoning: { maxFAR: 8.0, maxSCR: 0.75, maxHeight: 60, maxFloors: 20 }
      },
      { 
        name: 'Super High (FAR 12.0)', 
        zoning: { maxFAR: 12.0, maxSCR: 0.85, maxHeight: 100, maxFloors: 33 }
      },
      { 
        name: 'Low Coverage', 
        zoning: { maxFAR: 6.0, maxSCR: 0.3, maxHeight: 60, maxFloors: 20 }
      },
      { 
        name: 'High Coverage', 
        zoning: { maxFAR: 6.0, maxSCR: 0.8, maxHeight: 24, maxFloors: 8 }
      },
    ];

    for (const constraint of constraints) {
      await this.runTest(constraint.name, polygon, { zoning: constraint.zoning });
    }
  }

  // 4. PERFORMANCE STRESS TESTS
  async testPerformance() {
    console.log('\n⚡ PERFORMANCE TESTS');

    // Rapid fire requests
    const polygon = this.createRectangle(80, 60);
    const startTime = Date.now();
    const promises: Promise<TestResult>[] = [];

    // Send 100 concurrent requests
    for (let i = 0; i < 100; i++) {
      promises.push(this.runTest(`Concurrent-${i}`, polygon, undefined, false));
    }

    await Promise.all(promises);
    const totalTime = Date.now() - startTime;

    console.log(`✅ 100 concurrent requests completed in ${totalTime}ms`);
    console.log(`   Average: ${totalTime/100}ms per request`);
  }

  // 5. EDGE CASE TESTS
  async testEdgeCases() {
    console.log('\n🔧 EDGE CASE TESTS');

    // Tests that should SUCCEED
    const validEdgeCases = [
      { name: 'Very Long (500m)', polygon: this.createRectangle(500, 20) },
      { name: 'Concave', polygon: this.createConcave() },
      { name: 'With Hole', polygon: this.createWithHole() },
    ];

    // Tests that should FAIL (invalid inputs - this is correct behavior)
    const expectedFailures = [
      { name: 'Minimum Size (100m²)', polygon: this.createRectangle(10, 10), reason: 'Too small for building' },
      { name: 'Very Narrow (5m wide)', polygon: this.createRectangle(100, 5), reason: 'Too narrow for building' },
      { name: 'Nearly Triangle', polygon: [[0,0], [100,0], [50,0.1], [0,0.1]], reason: 'Degenerate polygon' },
    ];

    for (const edge of validEdgeCases) {
      await this.runTest(edge.name, edge.polygon);
    }

    console.log('\n  📋 Expected Failures (invalid inputs):');
    for (const edge of expectedFailures) {
      await this.runTest(edge.name, edge.polygon, undefined, true, true);
    }
  }

  // ============= QUALITY METRICS =============

  analyzeResults() {
    console.log('\n📊 ANALYSIS REPORT\n');
    console.log('='.repeat(80));

    // Separate expected failures from unexpected failures
    const expectedFailures = this.results.filter(r => r.expectedFailure && !r.success);
    const unexpectedFailures = this.results.filter(r => !r.expectedFailure && !r.success);
    const successes = this.results.filter(r => r.success && !r.expectedFailure);
    const validTests = this.results.filter(r => !r.expectedFailure);

    // 1. Success Rate (excluding expected failures)
    const successRate = (successes.length / validTests.length) * 100;
    console.log(`✅ Success Rate: ${successRate.toFixed(1)}% (${successes.length}/${validTests.length} valid tests)`);
    console.log(`   Expected Failures: ${expectedFailures.length} (correct rejections)`);

    // 2. Performance Statistics
    const times = successes.map(r => r.executionTime);
    if (times.length > 0) {
      console.log(`\n⚡ Performance:`);
      console.log(`   Min Time: ${Math.min(...times)}ms`);
      console.log(`   Max Time: ${Math.max(...times)}ms`);
      console.log(`   Avg Time: ${(times.reduce((a,b) => a+b, 0) / times.length).toFixed(1)}ms`);
    }

    // 3. Density Achievement
    if (successes.length > 0) {
      console.log(`\n🏗️ Density Achievement:`);
      const avgFar = successes.reduce((a,b) => a + b.far, 0) / successes.length;
      const avgScr = successes.reduce((a,b) => a + b.scr, 0) / successes.length;
      console.log(`   Average FAR: ${avgFar.toFixed(2)}`);
      console.log(`   Average SCR: ${(avgScr * 100).toFixed(1)}%`);
    }

    // 4. Configuration Generation
    const configs = successes.map(r => r.configurationsEvaluated);
    if (configs.length > 0) {
      console.log(`\n🔄 Configuration Generation:`);
      console.log(`   Min Configs: ${Math.min(...configs)}`);
      console.log(`   Max Configs: ${Math.max(...configs)}`);
      console.log(`   Avg Configs: ${(configs.reduce((a,b) => a+b, 0) / configs.length).toFixed(0)}`);
    }

    // 5. Unit Generation Efficiency
    if (successes.length > 0) {
      console.log(`\n🏠 Unit Generation:`);
      const unitsPerArea = successes.map(r => (r.totalUnits / r.area) * 10000);
      console.log(`   Avg Units/Hectare: ${(unitsPerArea.reduce((a,b) => a+b, 0) / unitsPerArea.length).toFixed(0)}`);
    }

    // 6. Quality Score
    const qualityScore = this.calculateQualityScore();
    console.log(`\n⭐ OVERALL QUALITY SCORE: ${qualityScore}/100`);

    // 7. Expected Failures (correct behavior)
    if (expectedFailures.length > 0) {
      console.log(`\n✅ Expected Failures (${expectedFailures.length}) - Correct Rejections:`);
      expectedFailures.forEach(f => {
        console.log(`   - ${f.testName}: ${f.error}`);
      });
    }

    // 8. Unexpected Failures (bugs)
    if (unexpectedFailures.length > 0) {
      console.log(`\n❌ Unexpected Failures (${unexpectedFailures.length}) - BUGS:`);
      unexpectedFailures.forEach(f => {
        console.log(`   - ${f.testName}: ${f.error}`);
      });
    } else {
      console.log(`\n✅ No unexpected failures!`);
    }

    // Save detailed results
    this.saveResults();
  }

  calculateQualityScore(): number {
    let score = 100;

    // Only count non-expected-failure tests
    const validTests = this.results.filter(r => !r.expectedFailure);
    const successes = validTests.filter(r => r.success);

    // Success rate (40 points) - 100% for all valid tests passing
    const successRate = successes.length / validTests.length;
    score = score * (0.4 * successRate + 0.6);

    if (successes.length === 0) return 0;

    // Performance (20 points) - penalize if avg > 1000ms
    const avgTime = successes.reduce((a,b) => a + b.executionTime, 0) / successes.length;
    if (avgTime > 1000) score -= Math.min(20, (avgTime - 1000) / 100);

    // Configuration diversity (20 points) - reward if > 1000 configs
    const avgConfigs = successes.reduce((a,b) => a + b.configurationsEvaluated, 0) / successes.length;
    if (avgConfigs < 1000) score -= (1000 - avgConfigs) / 50;

    // Density achievement (20 points)
    const avgFar = successes.reduce((a,b) => a + b.far, 0) / successes.length;
    if (avgFar < 2.0) score -= (2.0 - avgFar) * 10;

    return Math.max(0, Math.round(score));
  }

  // ============= HELPER METHODS =============

  private async runTest(
    name: string,
    polygon: number[][],
    constraints?: any,
    log: boolean = true,
    expectedFailure: boolean = false
  ): Promise<TestResult> {
    if (log) console.log(`\nTesting: ${name}`);

    const area = this.calculateArea(polygon);
    const startTime = Date.now();

    try {
      const response = await axios.post(this.baseUrl, {
        polygon,
        constraints
      });

      const executionTime = Date.now() - startTime;
      const data = response.data.data;

      const result: TestResult = {
        testName: name,
        polygon,
        area,
        executionTime,
        configurationsEvaluated: data.summary.optimization.configurationsEvaluated,
        far: data.summary.metrics.far,
        scr: data.summary.metrics.scr,
        totalUnits: data.summary.metrics.totalUnits,
        efficiency: data.summary.metrics.efficiency,
        success: true,
        expectedFailure
      };

      if (log) {
        if (expectedFailure) {
          console.log(`  ⚠️ Unexpected success (expected failure)`);
        } else {
          console.log(`  ✅ Success in ${executionTime}ms`);
          console.log(`  📊 FAR: ${result.far.toFixed(2)}, SCR: ${(result.scr*100).toFixed(1)}%, Units: ${result.totalUnits}`);
        }
      }

      this.results.push(result);
      return result;

    } catch (error: any) {
      // Extract error message properly
      let errorMessage = 'Unknown error';
      if (error.response?.data?.error?.message) {
        errorMessage = error.response.data.error.message;
      } else if (error.response?.data?.error) {
        errorMessage = typeof error.response.data.error === 'string'
          ? error.response.data.error
          : JSON.stringify(error.response.data.error);
      } else if (error.message) {
        errorMessage = error.message;
      }

      const result: TestResult = {
        testName: name,
        polygon,
        area,
        executionTime: Date.now() - startTime,
        configurationsEvaluated: 0,
        far: 0,
        scr: 0,
        totalUnits: 0,
        efficiency: 0,
        success: false,
        error: errorMessage,
        expectedFailure
      };

      if (log) {
        if (expectedFailure) {
          console.log(`  ✅ Expected failure: ${result.error}`);
        } else {
          console.log(`  ❌ Failed: ${result.error}`);
        }
      }

      this.results.push(result);
      return result;
    }
  }

  // Geometry creators
  private createRectangle(width: number, height: number): number[][] {
    return [[0,0], [width,0], [width,height], [0,height]];
  }

  private createLShape(w1: number, h1: number, w2: number, h2: number): number[][] {
    return [
      [0,0], [w1,0], [w1,h2], [w2,h2], [w2,h1], [0,h1]
    ];
  }

  private createUShape(width: number, height: number, thickness: number): number[][] {
    return [
      [0,0], [thickness,0], [thickness,height-thickness], 
      [width-thickness,height-thickness], [width-thickness,0],
      [width,0], [width,height], [0,height]
    ];
  }

  private createTriangle(size: number): number[][] {
    return [[0,0], [size,0], [size/2,size*0.866]];
  }

  private createRegularPolygon(sides: number, radius: number): number[][] {
    const points: number[][] = [];
    for (let i = 0; i < sides; i++) {
      const angle = (i * 2 * Math.PI) / sides;
      points.push([
        radius * Math.cos(angle) + radius,
        radius * Math.sin(angle) + radius
      ]);
    }
    return points;
  }

  private createIrregular(): number[][] {
    return [[0,0], [40,10], [80,0], [100,30], [90,60], [50,70], [10,50]];
  }

  private createConcave(): number[][] {
    return [[0,0], [60,0], [60,30], [40,30], [40,60], [60,60], [60,90], [0,90]];
  }

  private createWithHole(): number[][] {
    // Note: Real implementation would need proper hole handling
    return [[0,0], [100,0], [100,80], [0,80]];
  }

  private calculateArea(polygon: number[][]): number {
    let area = 0;
    for (let i = 0; i < polygon.length; i++) {
      const j = (i + 1) % polygon.length;
      area += polygon[i][0] * polygon[j][1];
      area -= polygon[j][0] * polygon[i][1];
    }
    return Math.abs(area / 2);
  }

  private saveResults() {
    const report = {
      timestamp: new Date().toISOString(),
      summary: {
        totalTests: this.results.length,
        successful: this.results.filter(r => r.success).length,
        failed: this.results.filter(r => !r.success).length,
        qualityScore: this.calculateQualityScore()
      },
      results: this.results
    };
    
    fs.writeFileSync(
      path.join(__dirname, `stress-test-report-${Date.now()}.json`),
      JSON.stringify(report, null, 2)
    );
    
    console.log('\n📁 Detailed report saved to stress-test-report-*.json');
  }
}

// ============= RUN ALL TESTS =============

async function runStressTests() {
  console.log('🚀 URBAN OPTIMIZER STRESS TEST SUITE');
  console.log('='.repeat(80));
  
  const tester = new UrbanOptimizerStressTest();
  
  try {
    await tester.testSizeVariations();
    await tester.testShapeComplexity();
    await tester.testConstraintVariations();
    await tester.testEdgeCases();
    await tester.testPerformance();
    
    tester.analyzeResults();
    
  } catch (error) {
    console.error('Test suite failed:', error);
  }
}

// Run if called directly
if (require.main === module) {
  runStressTests();
}

export { UrbanOptimizerStressTest, runStressTests };