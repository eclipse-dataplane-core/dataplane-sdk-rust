//  Copyright (c) 2026 Metaform Systems, Inc
//
//  This program and the accompanying materials are made available under the
//  terms of the Apache License, Version 2.0 which is available at
//  https://www.apache.org/licenses/LICENSE-2.0
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Contributors:
//         Metaform Systems, Inc. - initial API and implementation
//

use async_trait::async_trait;
use axum::Router;
use dataplane_sdk::core::error::HandlerResult;
use dataplane_sdk::core::model::messages::DataFlowStatusMessage;
use dataplane_sdk::core::model::participant::ParticipantContext;
use dataplane_sdk::sdk;
use dataplane_sdk::{
    core::{
        db::{
            control_plane::ControlPlaneRepo,
            data_flow::DataFlowRepo,
            tx::{Transaction, TransactionalContext},
        },
        error::DbResult,
        handler::DataFlowHandler,
        model::{control_plane::ControlPlane, data_flow::DataFlow},
    },
    sdk::DataPlaneSdk,
};
use mockall::mock;

use crate::router::{participants_router, router};

mock! {
    Tx{}

    #[async_trait]
    impl Transaction for Tx {
        async fn commit(self) -> DbResult<()>;
        async fn rollback(self) -> DbResult<()>;
    }
}

mock! {

    TxContext {}

    #[async_trait]
    impl TransactionalContext for TxContext {
        type Transaction = MockTx;
        async fn begin(&self) -> DbResult<MockTx>;
    }

}

mock! {
    Repo{}

    #[async_trait]
    impl DataFlowRepo for Repo {
        type Transaction = MockTx;
        async fn create(&self, tx: &mut MockTx, flow: &DataFlow) -> DbResult<()>;

        async fn update(&self, tx: &mut MockTx, flow: &DataFlow) -> DbResult<()>;

        async fn fetch_by_id(
            &self,
            tx: &mut MockTx,
            participant_context_id: &str,
            flow_id: &str,
        ) -> DbResult<Option<DataFlow>>;

        async fn delete(&self, tx: &mut MockTx, participant_context_id: &str, flow_id: &str) -> DbResult<()>;

    }
}

mock! {
    ControlPlaneRepo{}

    #[async_trait]
    impl ControlPlaneRepo for ControlPlaneRepo {
        type Transaction = MockTx;
        async fn create(&self, tx: &mut MockTx, control_plane: &ControlPlane) -> DbResult<()>;
        async fn fetch_by_id(
            &self,
            tx: &mut MockTx,
            control_plane_id: &str,
        ) -> DbResult<Option<ControlPlane>>;
    }
}

mock! {
    Handler {}

    #[async_trait]
    impl DataFlowHandler for Handler {
        type Transaction = MockTx;

        async fn can_handle(
            &self,
            flow: &DataFlow,
        ) -> HandlerResult<bool>;

        async fn on_start(
            &self,
            tx: &mut MockTx,
            flow: &DataFlow,
        ) -> HandlerResult<DataFlowStatusMessage>;

        async fn on_terminate(
            &self,
            tx: &mut MockTx,
            flow: &DataFlow,
        ) -> HandlerResult<()>;

        async fn on_prepare(
            &self,
            tx: &mut MockTx,
            flow: &DataFlow,
        ) -> HandlerResult<DataFlowStatusMessage>;

        async fn on_suspend(
            &self,
            tx: &mut MockTx,
            flow: &DataFlow,
        ) -> HandlerResult<()>;

        async fn on_started(
            &self,
            tx: &mut MockTx,
            flow: &DataFlow,
        ) -> HandlerResult<()>;
    }
}

struct TestCtx {
    base_url: String,
    app: Router<DataPlaneSdk<MockTxContext>>,
    participant_context: ParticipantContext,
    control_plane: ControlPlane,
}

impl TestCtx {
    pub fn app(&self, sdk: DataPlaneSdk<MockTxContext>) -> Router {
        let app = self.app.clone().with_state(sdk);
        app.layer(axum::Extension(self.participant_context.clone()))
            .layer(axum::Extension(self.control_plane.clone()))
    }
}

fn control_plane() -> ControlPlane {
    ControlPlane::builder()
        .id("control_plane_id")
        .url("http://localhost/callback")
        .build()
}

fn single_ctx() -> TestCtx {
    TestCtx {
        base_url: "/api/v1".to_string(),
        app: router(),
        participant_context: ParticipantContext::builder()
            .id("example-participant")
            .build(),
        control_plane: control_plane(),
    }
}

fn multi_participant_ctx() -> TestCtx {
    TestCtx {
        base_url: "/api/v1/example-participant".to_string(),
        app: participants_router(),
        participant_context: ParticipantContext::builder()
            .id("example-participant")
            .build(),
        control_plane: control_plane(),
    }
}

fn context() -> (MockTxContext, MockRepo, MockHandler) {
    (MockTxContext::new(), MockRepo::new(), MockHandler::new())
}

fn sdk(ctx: MockTxContext, repo: MockRepo, handler: MockHandler) -> DataPlaneSdk<MockTxContext> {
    DataPlaneSdk::builder(ctx)
        .with_repo(repo)
        .with_control_plane_repo(MockControlPlaneRepo::new())
        .with_handler(handler)
        .build()
        .unwrap()
}

mod start {
    use axum::{
        body::Body,
        http::{Request, StatusCode, header::CONTENT_TYPE},
    };
    use dataplane_sdk::core::{
        error::HandlerError,
        model::{
            data_address::DataAddress,
            data_flow::DataFlowState,
            messages::{DataFlowStartMessage, DataFlowStatusMessage},
        },
    };
    use http_body_util::BodyExt;
    use rstest::rstest;
    use tower::ServiceExt;

    use crate::api_tests::{MockTx, TestCtx, context, multi_participant_ctx, sdk, single_ctx};

    #[rstest]
    #[case(single_ctx())]
    #[case(multi_participant_ctx())]
    #[tokio::test]
    async fn start_flow_test(#[case] test_ctx: TestCtx) {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTx::new();
            tx.expect_commit().returning(|| Ok(()));
            Ok(tx)
        });

        repo.expect_create().returning(|_, _| Ok(()));

        handler.expect_can_handle().returning(|_| Ok(true));
        handler.expect_on_start().returning(|_, flow| {
            Ok(DataFlowStatusMessage::builder()
                .data_flow_id(flow.id.clone())
                .state(DataFlowState::Started)
                .build())
        });

        let app = test_ctx.app(sdk(ctx, repo, handler));

        let msg = DataFlowStartMessage::builder()
            .dataset_id("dataset_id")
            .participant_id("counter_party_id")
            .data_flow_id("process_id")
            .data_address(
                DataAddress::builder()
                    .endpoint_type("type")
                    .endpoint("endpoint")
                    .build(),
            )
            .agreement_id("agreement_id")
            .profile("transfer_type")
            .dataspace_context("dataspace_context")
            .message_id("message_id")
            .counter_party_id("counter_party_id")
            .build();

        let payload = serde_json::to_vec(&msg).unwrap();

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .header(CONTENT_TYPE, "application/json")
                    .uri(test_ctx.base_url + "/dataflows/start")
                    .body(Body::from(payload))
                    .unwrap(),
            )
            .await
            .unwrap();

        let body = response.into_body().collect().await.unwrap().to_bytes();

        let body: DataFlowStatusMessage = serde_json::from_slice(&body).unwrap();

        assert!(body.data_address.is_none());
    }

    /// A handler rejecting the request as invalid is reported as a client error.
    #[rstest]
    #[case(single_ctx())]
    #[case(multi_participant_ctx())]
    #[tokio::test]
    async fn start_flow_invalid_request_test(#[case] test_ctx: TestCtx) {
        let (mut ctx, repo, mut handler) = context();

        ctx.expect_begin().returning(|| Ok(MockTx::new()));

        handler.expect_can_handle().returning(|_| Ok(true));
        handler.expect_on_start().returning(|_, _| {
            Err(HandlerError::InvalidRequest(
                "data address not allowed for consumer pull".to_string(),
            ))
        });

        let app = test_ctx.app(sdk(ctx, repo, handler));

        let msg = DataFlowStartMessage::builder()
            .dataset_id("dataset_id")
            .participant_id("counter_party_id")
            .data_flow_id("process_id")
            .agreement_id("agreement_id")
            .profile("transfer_type")
            .dataspace_context("dataspace_context")
            .message_id("message_id")
            .counter_party_id("counter_party_id")
            .build();

        let payload = serde_json::to_vec(&msg).unwrap();

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .header(CONTENT_TYPE, "application/json")
                    .uri(test_ctx.base_url + "/dataflows/start")
                    .body(Body::from(payload))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body["error"], "data address not allowed for consumer pull");
    }
}

mod terminate {

    use axum::{
        body::Body,
        http::{Request, header::CONTENT_TYPE},
    };
    use dataplane_sdk::core::model::{
        data_flow::{DataFlow, DataFlowState, DataFlowType},
        messages::DataFlowTerminateMessage,
    };
    use rstest::rstest;
    use tower::ServiceExt;

    use crate::api_tests::{MockTx, TestCtx, context, multi_participant_ctx, sdk, single_ctx};

    #[rstest]
    #[case(single_ctx())]
    #[case(multi_participant_ctx())]
    #[tokio::test]
    async fn terminate_test(#[case] test_ctx: TestCtx) {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTx::new();
            tx.expect_commit().returning(|| Ok(()));
            Ok(tx)
        });

        repo.expect_fetch_by_id().returning(|_, _, _| {
            Ok(Some(
                DataFlow::builder()
                    .id("example-flow-id")
                    .state(DataFlowState::Started)
                    .counter_party_id("counter_party_id")
                    .participant_context_id("example-participant")
                    .dataset_id("dataset_id")
                    .agreement_id("agreement_id")
                    .dataspace_context("dataspace_context")
                    .participant_id("participant_id")
                    .control_plane_id("control_plane_id")
                    .profile("transfer_type")
                    .kind(DataFlowType::Provider)
                    .build(),
            ))
        });
        repo.expect_update().returning(|_, _| Ok(()));

        handler.expect_on_terminate().returning(|_, _flow| Ok(()));

        let app = test_ctx.app(sdk(ctx, repo, handler));

        let msg = DataFlowTerminateMessage::builder()
            .reason("dataset_id")
            .build();

        let payload = serde_json::to_vec(&msg).unwrap();

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .header(CONTENT_TYPE, "application/json")
                    .uri(format!(
                        "{}/dataflows/{}/terminate",
                        test_ctx.base_url, "example-flow-id"
                    ))
                    .body(Body::from(payload))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert!(
            response.status().is_success(),
            "Response was not successful: {:?}",
            response.status()
        );
    }
}

mod suspend {

    use axum::{
        body::Body,
        http::{Request, header::CONTENT_TYPE},
    };

    use dataplane_sdk::core::model::{
        data_flow::{DataFlow, DataFlowState, DataFlowType},
        messages::DataFlowTerminateMessage,
    };
    use rstest::rstest;
    use tower::ServiceExt;

    use crate::api_tests::{MockTx, TestCtx, context, multi_participant_ctx, sdk, single_ctx};

    #[rstest]
    #[case(single_ctx())]
    #[case(multi_participant_ctx())]
    #[tokio::test]
    async fn suspend_test(#[case] test_ctx: TestCtx) {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTx::new();
            tx.expect_commit().returning(|| Ok(()));
            Ok(tx)
        });

        repo.expect_fetch_by_id().returning(|_, _, _| {
            Ok(Some(
                DataFlow::builder()
                    .id("example-flow-id")
                    .state(DataFlowState::Started)
                    .counter_party_id("counter_party_id")
                    .participant_context_id("example-participant")
                    .dataset_id("dataset_id")
                    .agreement_id("agreement_id")
                    .dataspace_context("dataspace_context")
                    .participant_id("participant_id")
                    .control_plane_id("control_plane_id")
                    .profile("transfer_type")
                    .kind(DataFlowType::Provider)
                    .build(),
            ))
        });
        repo.expect_update().returning(|_, _| Ok(()));

        handler.expect_on_suspend().returning(|_, _flow| Ok(()));

        let app = test_ctx.app(sdk(ctx, repo, handler));

        let msg = DataFlowTerminateMessage::builder()
            .reason("dataset_id")
            .build();

        let payload = serde_json::to_vec(&msg).unwrap();

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .header(CONTENT_TYPE, "application/json")
                    .uri(format!(
                        "{}/dataflows/{}/suspend",
                        test_ctx.base_url, "example-flow-id"
                    ))
                    .body(Body::from(payload))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert!(
            response.status().is_success(),
            "Response was not successful: {:?}",
            response.status()
        );
    }
}

mod prepare {
    use axum::{
        body::Body,
        http::{Request, header::CONTENT_TYPE},
    };
    use dataplane_sdk::core::model::{
        data_flow::DataFlowState,
        messages::{DataFlowPrepareMessage, DataFlowStatusMessage},
    };
    use http_body_util::BodyExt;
    use rstest::rstest;
    use tower::ServiceExt;

    use crate::api_tests::{MockTx, TestCtx, context, multi_participant_ctx, sdk, single_ctx};

    #[rstest]
    #[case(single_ctx())]
    #[case(multi_participant_ctx())]
    #[tokio::test]
    async fn prepare_flow_test(#[case] test_ctx: TestCtx) {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTx::new();
            tx.expect_commit().returning(|| Ok(()));
            Ok(tx)
        });

        repo.expect_create().returning(|_, _| Ok(()));

        handler.expect_can_handle().returning(|_| Ok(true));
        handler.expect_on_prepare().returning(|_, flow| {
            Ok(DataFlowStatusMessage::builder()
                .data_flow_id(flow.id.clone())
                .state(DataFlowState::Prepared)
                .build())
        });

        let app = test_ctx.app(sdk(ctx, repo, handler));

        let msg = DataFlowPrepareMessage::builder()
            .dataset_id("dataset_id")
            .participant_id("counter_party_id")
            .data_flow_id("process_id")
            .agreement_id("agreement_id")
            .profile("transfer_type")
            .dataspace_context("dataspace_context")
            .message_id("message_id")
            .counter_party_id("counter_party_id")
            .build();

        let payload = serde_json::to_vec(&msg).unwrap();

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .header(CONTENT_TYPE, "application/json")
                    .uri(test_ctx.base_url + "/dataflows/prepare")
                    .body(Body::from(payload))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert!(
            response.status().is_success(),
            "Response was not successful: {:?}",
            response.status()
        );

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let body: DataFlowStatusMessage = serde_json::from_slice(&body).unwrap();

        assert!(matches!(body.state, DataFlowState::Prepared));
    }
}

mod started {
    use axum::{
        body::Body,
        http::{Request, header::CONTENT_TYPE},
    };
    use dataplane_sdk::core::model::{
        data_flow::{DataFlow, DataFlowState, DataFlowType},
        messages::DataFlowStartedNotificationMessage,
    };
    use rstest::rstest;
    use tower::ServiceExt;

    use crate::api_tests::{MockTx, TestCtx, context, multi_participant_ctx, sdk, single_ctx};

    #[rstest]
    #[case(single_ctx())]
    #[case(multi_participant_ctx())]
    #[tokio::test]
    async fn started_flow_test(#[case] test_ctx: TestCtx) {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTx::new();
            tx.expect_commit().returning(|| Ok(()));
            Ok(tx)
        });

        repo.expect_fetch_by_id().returning(|_, _, _| {
            Ok(Some(
                DataFlow::builder()
                    .id("example-flow-id")
                    .state(DataFlowState::Started)
                    .counter_party_id("counter_party_id")
                    .participant_context_id("example-participant")
                    .dataset_id("dataset_id")
                    .agreement_id("agreement_id")
                    .dataspace_context("dataspace_context")
                    .participant_id("participant_id")
                    .control_plane_id("control_plane_id")
                    .profile("transfer_type")
                    .kind(DataFlowType::Provider)
                    .build(),
            ))
        });
        repo.expect_update().returning(|_, _| Ok(()));

        handler.expect_on_started().returning(|_, _flow| Ok(()));

        let app = test_ctx.app(sdk(ctx, repo, handler));

        let msg = DataFlowStartedNotificationMessage::builder().build();
        let payload = serde_json::to_vec(&msg).unwrap();

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .header(CONTENT_TYPE, "application/json")
                    .uri(format!(
                        "{}/dataflows/{}/started",
                        test_ctx.base_url, "example-flow-id"
                    ))
                    .body(Body::from(payload))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert!(
            response.status().is_success(),
            "Response was not successful: {:?}",
            response.status()
        );
    }
}

mod completed {
    use axum::{body::Body, http::Request};
    use dataplane_sdk::core::model::data_flow::{DataFlow, DataFlowState, DataFlowType};
    use rstest::rstest;
    use tower::ServiceExt;

    use crate::api_tests::{MockTx, TestCtx, context, multi_participant_ctx, sdk, single_ctx};

    #[rstest]
    #[case(single_ctx())]
    #[case(multi_participant_ctx())]
    #[tokio::test]
    async fn completed_flow_test(#[case] test_ctx: TestCtx) {
        let (mut ctx, mut repo, handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTx::new();
            tx.expect_commit().returning(|| Ok(()));
            Ok(tx)
        });

        repo.expect_fetch_by_id().returning(|_, _, _| {
            Ok(Some(
                DataFlow::builder()
                    .id("example-flow-id")
                    .state(DataFlowState::Started)
                    .counter_party_id("counter_party_id")
                    .participant_context_id("example-participant")
                    .dataset_id("dataset_id")
                    .agreement_id("agreement_id")
                    .dataspace_context("dataspace_context")
                    .participant_id("participant_id")
                    .control_plane_id("control_plane_id")
                    .profile("transfer_type")
                    .kind(DataFlowType::Provider)
                    .build(),
            ))
        });
        repo.expect_update().returning(|_, _| Ok(()));

        let app = test_ctx.app(sdk(ctx, repo, handler));

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!(
                        "{}/dataflows/{}/completed",
                        test_ctx.base_url, "example-flow-id"
                    ))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert!(
            response.status().is_success(),
            "Response was not successful: {:?}",
            response.status()
        );
    }
}

mod flow_status {
    use axum::{body::Body, http::Request};
    use dataplane_sdk::core::model::{
        data_flow::{DataFlow, DataFlowState, DataFlowType},
        messages::DataFlowStatusResponseMessage,
    };
    use http_body_util::BodyExt;
    use rstest::rstest;
    use tower::ServiceExt;

    use crate::api_tests::{MockTx, TestCtx, context, multi_participant_ctx, sdk, single_ctx};

    #[rstest]
    #[case(single_ctx())]
    #[case(multi_participant_ctx())]
    #[tokio::test]
    async fn flow_status_test(#[case] test_ctx: TestCtx) {
        let (mut ctx, mut repo, handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTx::new();
            tx.expect_commit().returning(|| Ok(()));
            Ok(tx)
        });

        repo.expect_fetch_by_id().returning(|_, _, _| {
            Ok(Some(
                DataFlow::builder()
                    .id("example-flow-id")
                    .state(DataFlowState::Started)
                    .counter_party_id("counter_party_id")
                    .participant_context_id("example-participant")
                    .dataset_id("dataset_id")
                    .agreement_id("agreement_id")
                    .dataspace_context("dataspace_context")
                    .participant_id("participant_id")
                    .control_plane_id("control_plane_id")
                    .profile("transfer_type")
                    .kind(DataFlowType::Provider)
                    .build(),
            ))
        });

        let app = test_ctx.app(sdk(ctx, repo, handler));

        let response = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(format!(
                        "{}/dataflows/{}/status",
                        test_ctx.base_url, "example-flow-id"
                    ))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert!(
            response.status().is_success(),
            "Response was not successful: {:?}",
            response.status()
        );

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let body: DataFlowStatusResponseMessage = serde_json::from_slice(&body).unwrap();

        assert_eq!(body.data_flow_id, "example-flow-id");
        assert!(matches!(body.state, DataFlowState::Started));
    }
}

mod resume {
    use axum::{
        body::Body,
        http::{Request, StatusCode, header::CONTENT_TYPE},
    };
    use dataplane_sdk::core::model::{
        data_flow::{DataFlow, DataFlowState, DataFlowType},
        messages::{DataFlowResumeMessage, DataFlowStatusMessage},
    };
    use http_body_util::BodyExt;
    use rstest::rstest;
    use tower::ServiceExt;

    use crate::api_tests::{MockTx, TestCtx, context, multi_participant_ctx, sdk, single_ctx};

    #[rstest]
    #[case(single_ctx())]
    #[case(multi_participant_ctx())]
    #[tokio::test]
    async fn resume_flow_test(#[case] test_ctx: TestCtx) {
        let (mut ctx, mut repo, handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTx::new();
            tx.expect_commit().returning(|| Ok(()));
            Ok(tx)
        });

        repo.expect_fetch_by_id().returning(|_, _, _| {
            Ok(Some(
                DataFlow::builder()
                    .id("example-flow-id")
                    .state(DataFlowState::Suspended)
                    .counter_party_id("counter_party_id")
                    .participant_context_id("example-participant")
                    .dataset_id("dataset_id")
                    .agreement_id("agreement_id")
                    .dataspace_context("dataspace_context")
                    .participant_id("participant_id")
                    .control_plane_id("control_plane_id")
                    .profile("transfer_type")
                    .kind(DataFlowType::Provider)
                    .build(),
            ))
        });
        repo.expect_update().returning(|_, _| Ok(()));

        let app = test_ctx.app(sdk(ctx, repo, handler));

        let msg = DataFlowResumeMessage::builder().build();
        let payload = serde_json::to_vec(&msg).unwrap();

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .header(CONTENT_TYPE, "application/json")
                    .uri(format!(
                        "{}/dataflows/{}/resume",
                        test_ctx.base_url, "example-flow-id"
                    ))
                    .body(Body::from(payload))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert!(
            response.status().is_success(),
            "Response was not successful: {:?}",
            response.status()
        );

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let body: DataFlowStatusMessage = serde_json::from_slice(&body).unwrap();

        assert!(matches!(body.state, DataFlowState::Started));
    }

    /// Resuming a flow in a state that cannot be resumed is a client error.
    #[rstest]
    #[case(single_ctx())]
    #[case(multi_participant_ctx())]
    #[tokio::test]
    async fn resume_terminated_flow_test(#[case] test_ctx: TestCtx) {
        let (mut ctx, mut repo, handler) = context();

        ctx.expect_begin().returning(|| Ok(MockTx::new()));

        repo.expect_fetch_by_id().returning(|_, _, _| {
            Ok(Some(
                DataFlow::builder()
                    .id("example-flow-id")
                    .state(DataFlowState::Terminated)
                    .counter_party_id("counter_party_id")
                    .participant_context_id("example-participant")
                    .dataset_id("dataset_id")
                    .agreement_id("agreement_id")
                    .dataspace_context("dataspace_context")
                    .participant_id("participant_id")
                    .control_plane_id("control_plane_id")
                    .profile("transfer_type")
                    .kind(DataFlowType::Provider)
                    .build(),
            ))
        });
        repo.expect_update().times(0);

        let app = test_ctx.app(sdk(ctx, repo, handler));

        let msg = DataFlowResumeMessage::builder().build();
        let payload = serde_json::to_vec(&msg).unwrap();

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .header(CONTENT_TYPE, "application/json")
                    .uri(format!(
                        "{}/dataflows/{}/resume",
                        test_ctx.base_url, "example-flow-id"
                    ))
                    .body(Body::from(payload))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}
