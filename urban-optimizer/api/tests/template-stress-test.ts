/**
 * Template Stress Test
 *
 * Tests all building templates with appropriate parcel sizes
 * to verify template selection and optimization works correctly.
 */

import { OptimizerService } from '../src/services/optimizer.service';

interface TemplateTestCase {
  name: string;
  category: string;
  polygon: [number, number][];
  expectedMinUnits: number;
  expectedMinFAR: number;
}

// Test cases designed to match each template's applicability criteria
const templateTestCases: TemplateTestCase[] = [
  // Garden templates (500-3000 m²)
  {
    name: 'garden-walkup-small',
    category: 'garden',
    polygon: [[0, 0], [30, 0], [30, 25], [0, 25]], // 750 m²
    expectedMinUnits: 5,
    expectedMinFAR: 0.5,
  },
  {
    name: 'garden-walkup-medium',
    category: 'garden',
    polygon: [[0, 0], [50, 0], [50, 40], [0, 40]], // 2000 m²
    expectedMinUnits: 15,
    expectedMinFAR: 0.8,
  },
  {
    name: 'garden-courtyard',
    category: 'garden',
    polygon: [[0, 0], [55, 0], [55, 50], [0, 50]], // 2750 m²
    expectedMinUnits: 20,
    expectedMinFAR: 1.0,
  },

  // Wrap templates (3000-25000 m²)
  {
    name: 'wrap-single-sided',
    category: 'wrap',
    polygon: [[0, 0], [80, 0], [80, 45], [0, 45]], // 3600 m²
    expectedMinUnits: 40,
    expectedMinFAR: 2.0,
  },
  {
    name: 'wrap-three-sided-small',
    category: 'wrap',
    polygon: [[0, 0], [70, 0], [70, 60], [0, 60]], // 4200 m²
    expectedMinUnits: 50,
    expectedMinFAR: 2.5,
  },
  {
    name: 'wrap-three-sided-large',
    category: 'wrap',
    polygon: [[0, 0], [100, 0], [100, 80], [0, 80]], // 8000 m²
    expectedMinUnits: 100,
    expectedMinFAR: 3.0,
  },
  {
    name: 'wrap-four-sided',
    category: 'wrap',
    polygon: [[0, 0], [110, 0], [110, 90], [0, 90]], // 9900 m²
    expectedMinUnits: 120,
    expectedMinFAR: 3.5,
  },
  {
    name: 'wrap-four-sided-retail',
    category: 'wrap',
    polygon: [[0, 0], [120, 0], [120, 100], [0, 100]], // 12000 m²
    expectedMinUnits: 150,
    expectedMinFAR: 3.5,
  },
  {
    name: 'wrap-affordable',
    category: 'wrap',
    polygon: [[0, 0], [90, 0], [90, 70], [0, 70]], // 6300 m²
    expectedMinUnits: 80,
    expectedMinFAR: 2.5,
  },

  // Podium templates (5000-50000 m²)
  {
    name: 'podium-type-ia-small',
    category: 'podium',
    polygon: [[0, 0], [80, 0], [80, 70], [0, 70]], // 5600 m²
    expectedMinUnits: 60,
    expectedMinFAR: 3.0,
  },
  {
    name: 'podium-type-ia-large',
    category: 'podium',
    polygon: [[0, 0], [130, 0], [130, 100], [0, 100]], // 13000 m²
    expectedMinUnits: 150,
    expectedMinFAR: 4.0,
  },
  {
    name: 'podium-retail',
    category: 'podium',
    polygon: [[0, 0], [100, 0], [100, 80], [0, 80]], // 8000 m²
    expectedMinUnits: 100,
    expectedMinFAR: 3.5,
  },
  {
    name: 'podium-parking',
    category: 'podium',
    polygon: [[0, 0], [110, 0], [110, 90], [0, 90]], // 9900 m²
    expectedMinUnits: 120,
    expectedMinFAR: 3.5,
  },
  {
    name: 'podium-luxury',
    category: 'podium',
    polygon: [[0, 0], [90, 0], [90, 75], [0, 75]], // 6750 m²
    expectedMinUnits: 40,
    expectedMinFAR: 2.5,
  },

  // Tower templates (10000+ m²)
  {
    name: 'tower-point-single',
    category: 'tower',
    polygon: [[0, 0], [50, 0], [50, 45], [0, 45]], // 2250 m² (small tower site)
    expectedMinUnits: 80,
    expectedMinFAR: 5.0,
  },
  {
    name: 'tower-point-multiple',
    category: 'tower',
    polygon: [[0, 0], [150, 0], [150, 120], [0, 120]], // 18000 m²
    expectedMinUnits: 300,
    expectedMinFAR: 5.0,
  },
  {
    name: 'tower-slab',
    category: 'tower',
    polygon: [[0, 0], [120, 0], [120, 50], [0, 50]], // 6000 m² (elongated)
    expectedMinUnits: 150,
    expectedMinFAR: 5.0,
  },
  {
    name: 'tower-l-shaped',
    category: 'tower',
    polygon: [[0, 0], [100, 0], [100, 80], [0, 80]], // 8000 m²
    expectedMinUnits: 180,
    expectedMinFAR: 5.0,
  },
  {
    name: 'tower-podium',
    category: 'tower',
    polygon: [[0, 0], [140, 0], [140, 110], [0, 110]], // 15400 m²
    expectedMinUnits: 250,
    expectedMinFAR: 5.0,
  },
  {
    name: 'tower-transit',
    category: 'tower',
    polygon: [[0, 0], [60, 0], [60, 55], [0, 55]], // 3300 m² (transit-oriented)
    expectedMinUnits: 120,
    expectedMinFAR: 6.0,
  },
];

// Additional edge case tests
const edgeCaseTests: TemplateTestCase[] = [
  // Very small parcel
  {
    name: 'edge-tiny-parcel',
    category: 'edge',
    polygon: [[0, 0], [18, 0], [18, 15], [0, 15]], // 270 m²
    expectedMinUnits: 0,
    expectedMinFAR: 0,
  },
  // Very large parcel
  {
    name: 'edge-massive-parcel',
    category: 'edge',
    polygon: [[0, 0], [300, 0], [300, 250], [0, 250]], // 75000 m²
    expectedMinUnits: 500,
    expectedMinFAR: 3.0,
  },
  // Narrow parcel
  {
    name: 'edge-narrow-parcel',
    category: 'edge',
    polygon: [[0, 0], [100, 0], [100, 15], [0, 15]], // 1500 m², very narrow
    expectedMinUnits: 10,
    expectedMinFAR: 1.0,
  },
  // L-shaped parcel
  {
    name: 'edge-l-shaped-parcel',
    category: 'edge',
    polygon: [[0, 0], [80, 0], [80, 40], [40, 40], [40, 80], [0, 80]], // L-shape
    expectedMinUnits: 50,
    expectedMinFAR: 2.0,
  },
  // Triangular parcel
  {
    name: 'edge-triangle-parcel',
    category: 'edge',
    polygon: [[0, 0], [100, 0], [50, 80]], // Triangle ~4000 m²
    expectedMinUnits: 30,
    expectedMinFAR: 1.5,
  },
];

interface TestResult {
  name: string;
  category: string;
  success: boolean;
  area: number;
  units: number;
  far: number;
  scr: number;
  gfa: number;
  configurationsGenerated: number;
  templateUsed: string | null;
  parkingStrategy: string | null;
  executionTime: number;
  error?: string;
}

async function runStressTest(): Promise<void> {
  console.log('='.repeat(60));
  console.log('TEMPLATE STRESS TEST');
  console.log('='.repeat(60));
  console.log('');

  const optimizer = new OptimizerService();
  await optimizer.initialize();

  const results: TestResult[] = [];
  const allTests = [...templateTestCases, ...edgeCaseTests];

  console.log(`Running ${allTests.length} test cases...\n`);

  for (const testCase of allTests) {
    const startTime = Date.now();
    let result: TestResult;

    try {
      const optimizationResult = await optimizer.optimize({
        polygon: testCase.polygon,
      });

      const building = optimizationResult.buildings?.[0];
      const summary = optimizationResult.summary;

      result = {
        name: testCase.name,
        category: testCase.category,
        success: true,
        area: summary?.optimization?.inputArea || 0,
        units: summary?.metrics?.totalUnits || 0,
        far: summary?.metrics?.far || 0,
        scr: summary?.metrics?.scr || 0,
        gfa: summary?.metrics?.totalGFA || 0,
        configurationsGenerated: summary?.optimization?.configurationsGenerated || 0,
        templateUsed: building?.template?.id || null,
        parkingStrategy: building?.parking?.strategy || null,
        executionTime: Date.now() - startTime,
      };

      // Check if meets minimum expectations
      if (testCase.expectedMinUnits > 0) {
        if (result.units < testCase.expectedMinUnits * 0.5) {
          result.success = false;
          result.error = `Units ${result.units} below 50% of expected ${testCase.expectedMinUnits}`;
        }
        if (result.far < testCase.expectedMinFAR * 0.3) {
          result.success = false;
          result.error = `FAR ${result.far.toFixed(2)} below 30% of expected ${testCase.expectedMinFAR}`;
        }
      }
    } catch (error) {
      result = {
        name: testCase.name,
        category: testCase.category,
        success: false,
        area: 0,
        units: 0,
        far: 0,
        scr: 0,
        gfa: 0,
        configurationsGenerated: 0,
        templateUsed: null,
        parkingStrategy: null,
        executionTime: Date.now() - startTime,
        error: error instanceof Error ? error.message : String(error),
      };
    }

    results.push(result);

    // Print progress
    const status = result.success ? '✓' : '✗';
    const template = result.templateUsed ? `[${result.templateUsed}]` : '[standard]';
    console.log(
      `${status} ${result.name.padEnd(25)} | ` +
      `Area: ${result.area.toFixed(0).padStart(6)}m² | ` +
      `Units: ${String(result.units).padStart(4)} | ` +
      `FAR: ${result.far.toFixed(2).padStart(5)} | ` +
      `Configs: ${String(result.configurationsGenerated).padStart(5)} | ` +
      `${template} | ` +
      `${result.executionTime}ms`
    );

    if (result.error) {
      console.log(`  └─ Error: ${result.error}`);
    }
  }

  // Print summary
  console.log('\n' + '='.repeat(60));
  console.log('SUMMARY');
  console.log('='.repeat(60));

  const successful = results.filter((r) => r.success);
  const failed = results.filter((r) => !r.success);
  const templatesUsed = results.filter((r) => r.templateUsed !== null);

  console.log(`Total Tests:     ${results.length}`);
  console.log(`Successful:      ${successful.length} (${((successful.length / results.length) * 100).toFixed(1)}%)`);
  console.log(`Failed:          ${failed.length}`);
  console.log(`Templates Used:  ${templatesUsed.length} (${((templatesUsed.length / results.length) * 100).toFixed(1)}%)`);

  // Stats by category
  console.log('\nBy Category:');
  const categories = [...new Set(results.map((r) => r.category))];
  for (const cat of categories) {
    const catResults = results.filter((r) => r.category === cat);
    const catSuccess = catResults.filter((r) => r.success).length;
    const catTemplates = catResults.filter((r) => r.templateUsed !== null).length;
    console.log(
      `  ${cat.padEnd(10)}: ${catSuccess}/${catResults.length} success, ${catTemplates} with templates`
    );
  }

  // Performance stats
  const totalTime = results.reduce((sum, r) => sum + r.executionTime, 0);
  const avgTime = totalTime / results.length;
  const maxTime = Math.max(...results.map((r) => r.executionTime));
  const minTime = Math.min(...results.map((r) => r.executionTime));

  console.log('\nPerformance:');
  console.log(`  Total Time:    ${totalTime}ms`);
  console.log(`  Average:       ${avgTime.toFixed(1)}ms`);
  console.log(`  Min:           ${minTime}ms`);
  console.log(`  Max:           ${maxTime}ms`);

  // Density stats
  const avgUnits = results.reduce((sum, r) => sum + r.units, 0) / results.length;
  const avgFAR = results.reduce((sum, r) => sum + r.far, 0) / results.length;
  const totalConfigs = results.reduce((sum, r) => sum + r.configurationsGenerated, 0);

  console.log('\nDensity Metrics:');
  console.log(`  Average Units: ${avgUnits.toFixed(1)}`);
  console.log(`  Average FAR:   ${avgFAR.toFixed(2)}`);
  console.log(`  Total Configs: ${totalConfigs}`);

  // Failed tests details
  if (failed.length > 0) {
    console.log('\nFailed Tests:');
    for (const f of failed) {
      console.log(`  - ${f.name}: ${f.error}`);
    }
  }

  console.log('\n' + '='.repeat(60));
  console.log(failed.length === 0 ? 'ALL TESTS PASSED!' : `${failed.length} TESTS FAILED`);
  console.log('='.repeat(60));

  // Exit with appropriate code
  process.exit(failed.length > 0 ? 1 : 0);
}

// Run the test
runStressTest().catch((error) => {
  console.error('Stress test failed:', error);
  process.exit(1);
});
