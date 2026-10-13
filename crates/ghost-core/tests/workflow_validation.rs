use ghost_core::workflow::{Workflow, WorkflowTask, WorkflowValidationError};

fn legacy_execution_order(tasks: &[WorkflowTask]) -> Vec<usize> {
    fn visit(index: usize, tasks: &[WorkflowTask], visited: &mut [bool], order: &mut Vec<usize>) {
        if visited[index] {
            return;
        }
        visited[index] = true;
        for dependency in &tasks[index].depends_on {
            if let Some(dependency_index) = tasks.iter().position(|task| &task.id == dependency) {
                visit(dependency_index, tasks, visited, order);
            }
        }
        order.push(index);
    }

    let mut visited = vec![false; tasks.len()];
    let mut order = Vec::new();
    for index in 0..tasks.len() {
        visit(index, tasks, &mut visited, &mut order);
    }
    order
}

#[test]
fn execution_order_fails_closed_for_missing_dependency() {
    let workflow = Workflow::new("missing-dependency")
        .add_task(WorkflowTask::new("build", "build").depends_on("absent"));

    assert!(workflow.execution_order().is_empty());
    assert_eq!(
        workflow.checked_execution_order(),
        Err(WorkflowValidationError::MissingDependency {
            task_id: "build".into(),
            dependency: "absent".into(),
        })
    );
}

#[test]
fn rejects_whitespace_only_task_id_without_normalizing_ids() {
    let blank = Workflow::new("blank").add_task(WorkflowTask::new(" \t", "build"));
    assert_eq!(
        blank.validate(),
        Err(WorkflowValidationError::BlankId { index: 0 })
    );
    assert!(blank.execution_order().is_empty());

    let exact = Workflow::new("exact-identifiers")
        .add_task(WorkflowTask::new(" alpha ", "build"))
        .add_task(WorkflowTask::new("publish", "publish").depends_on("alpha"));
    assert_eq!(
        exact.validate(),
        Err(WorkflowValidationError::MissingDependency {
            task_id: "publish".into(),
            dependency: "alpha".into(),
        })
    );
    assert!(exact.execution_order().is_empty());
}

#[test]
fn rejects_duplicate_task_ids() {
    let workflow = Workflow::new("duplicates")
        .add_task(WorkflowTask::new("build", "build"))
        .add_task(WorkflowTask::new("build", "publish"));

    assert_eq!(
        workflow.checked_execution_order(),
        Err(WorkflowValidationError::DuplicateId {
            id: "build".into(),
            first_index: 0,
            duplicate_index: 1,
        })
    );
    assert!(workflow.execution_order().is_empty());
}

#[test]
fn rejects_self_dependency_cycle() {
    let workflow = Workflow::new("self-cycle")
        .add_task(WorkflowTask::new("build", "build").depends_on("build"));

    assert_eq!(
        workflow.checked_execution_order(),
        Err(WorkflowValidationError::Cycle {
            task_ids: vec!["build".into(), "build".into()],
        })
    );
    assert!(workflow.execution_order().is_empty());
}

#[test]
fn rejects_multi_node_cycle() {
    let workflow = Workflow::new("cycle")
        .add_task(WorkflowTask::new("a", "build").depends_on("b"))
        .add_task(WorkflowTask::new("b", "build").depends_on("c"))
        .add_task(WorkflowTask::new("c", "build").depends_on("a"));

    assert_eq!(
        workflow.checked_execution_order(),
        Err(WorkflowValidationError::Cycle {
            task_ids: vec!["a".into(), "b".into(), "c".into(), "a".into()],
        })
    );
    assert!(workflow.execution_order().is_empty());
}

#[test]
fn rejects_cycle_in_disconnected_component_without_partial_order() {
    let workflow = Workflow::new("disconnected-cycle")
        .add_task(WorkflowTask::new("independent", "build"))
        .add_task(WorkflowTask::new("a", "build").depends_on("b"))
        .add_task(WorkflowTask::new("b", "build").depends_on("a"));

    assert!(matches!(
        workflow.checked_execution_order(),
        Err(WorkflowValidationError::Cycle { .. })
    ));
    assert!(workflow.execution_order().is_empty());
}

#[test]
fn valid_branching_order_is_deterministic() {
    let workflow = Workflow::new("branching")
        .add_task(WorkflowTask::new("a", "analyze"))
        .add_task(WorkflowTask::new("b1", "generate").depends_on("a"))
        .add_task(WorkflowTask::new("b2", "generate").depends_on("a"))
        .add_task(
            WorkflowTask::new("c", "combine")
                .depends_on("b1")
                .depends_on("b2"),
        );

    assert_eq!(workflow.validate(), Ok(()));
    assert_eq!(workflow.checked_execution_order(), Ok(vec![0, 1, 2, 3]));
    assert_eq!(workflow.execution_order(), vec![0, 1, 2, 3]);
}

#[test]
fn supports_forward_dependencies_and_disconnected_valid_nodes() {
    let workflow = Workflow::new("forward")
        .add_task(WorkflowTask::new("publish", "publish").depends_on("build"))
        .add_task(WorkflowTask::new("build", "build"))
        .add_task(WorkflowTask::new("independent", "check"));

    assert_eq!(workflow.validate(), Ok(()));
    assert_eq!(workflow.checked_execution_order(), Ok(vec![1, 0, 2]));
}

#[test]
fn accepts_empty_workflows_and_repeated_dependency_edges() {
    let empty = Workflow::new("empty");
    assert_eq!(empty.validate(), Ok(()));
    assert_eq!(empty.checked_execution_order(), Ok(Vec::new()));
    assert!(empty.execution_order().is_empty());

    let repeated = Workflow::new("repeated")
        .add_task(WorkflowTask::new("a", "build"))
        .add_task(
            WorkflowTask::new("b", "publish")
                .depends_on("a")
                .depends_on("a"),
        );
    assert_eq!(repeated.validate(), Ok(()));
    assert_eq!(repeated.checked_execution_order(), Ok(vec![0, 1]));
}

#[test]
fn execution_order_matches_previous_dfs_for_valid_graph() {
    let workflow = Workflow::new("compatibility")
        .add_task(WorkflowTask::new("ship", "ship").depends_on("package"))
        .add_task(WorkflowTask::new("lint", "lint"))
        .add_task(WorkflowTask::new("package", "package").depends_on("lint"))
        .add_task(WorkflowTask::new("notify", "notify").depends_on("ship"));

    assert_eq!(
        workflow.execution_order(),
        legacy_execution_order(&workflow.tasks)
    );
}

#[test]
fn validates_deep_forward_chain_without_recursion() {
    const DEPTH: usize = 10_000;
    let tasks = (0..DEPTH)
        .map(|index| {
            let mut task = WorkflowTask::new(format!("task-{index}"), "build");
            if index + 1 < DEPTH {
                task.depends_on.push(format!("task-{}", index + 1));
            }
            task
        })
        .collect();
    let workflow = Workflow {
        name: "deep".into(),
        description: None,
        tasks,
    };

    let order = workflow
        .checked_execution_order()
        .expect("deep graph is valid");
    assert_eq!(order.len(), DEPTH);
    assert_eq!(order.first(), Some(&(DEPTH - 1)));
    assert_eq!(order.last(), Some(&0));
}

#[test]
fn validation_errors_display_context_and_implement_error() {
    let error = WorkflowValidationError::MissingDependency {
        task_id: "publish".into(),
        dependency: "build".into(),
    };

    assert_eq!(
        error.to_string(),
        "workflow task `publish` depends on missing task `build`"
    );
    let _: &dyn std::error::Error = &error;
}
