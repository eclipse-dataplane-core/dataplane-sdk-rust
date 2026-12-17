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

use crate::core::{
    db::{data_flow::MockDataFlowRepo, tx::MockTransactionalContext},
    handler::MockDataFlowHandler,
    model::{
        data_address::DataAddress,
        data_flow::{DataFlow, DataFlowState, DataFlowType},
        messages::{DataFlowPrepareMessage, DataFlowStartMessage},
    },
};

mod prepare {

    use std::future;

    use crate::{
        core::{
            db::tx::MockTransaction,
            error::{DbError, HandlerError},
            model::{data_flow::DataFlowState, messages::DataFlowStatusMessage},
        },
        error::SdkError,
        sdk::DataPlaneSdk,
        sdk_test::{context, prepare_message},
    };

    #[tokio::test]
    async fn prepare() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_create()
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        handler
            .expect_can_handle()
            .returning(|_| Box::pin(future::ready(Ok(true))));

        handler.expect_on_prepare().returning(|_, _| {
            Box::pin(future::ready(Ok(DataFlowStatusMessage::builder()
                .state(DataFlowState::Prepared)
                .data_flow_id("flow-id")
                .build())))
        });

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .prepare("participant", "control-plane", prepare_message())
            .await
            .unwrap();

        assert!(response.data_address.is_none());
    }

    #[tokio::test]
    async fn prepare_begin_fails() {
        let (mut ctx, repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            Box::pin(future::ready(Err(DbError::Generic(
                "Begin failed".to_string().into(),
            ))))
        });

        handler
            .expect_can_handle()
            .returning(|_| Box::pin(future::ready(Ok(true))));

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .prepare("participant", "control-plane", prepare_message())
            .await;

        assert!(matches!(response, Err(SdkError::Repo(DbError::Generic(_)))));
    }

    #[tokio::test]
    async fn prepare_create_fails() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin()
            .returning(|| Box::pin(future::ready(Ok(MockTransaction::new()))));

        repo.expect_create().returning(|_, _| {
            Box::pin(future::ready(Err(DbError::AlreadyExists(
                "Data flow already exists".to_string(),
            ))))
        });

        handler.expect_on_prepare().returning(|_, _| {
            Box::pin(future::ready(Ok(DataFlowStatusMessage::builder()
                .data_flow_id("flow-id")
                .state(DataFlowState::Prepared)
                .build())))
        });

        handler
            .expect_can_handle()
            .returning(|_| Box::pin(future::ready(Ok(true))));

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .prepare("participant", "control-plane", prepare_message())
            .await;

        assert!(matches!(
            response,
            Err(SdkError::Repo(DbError::AlreadyExists(_)))
        ));
    }

    #[tokio::test]
    async fn prepare_handler_fails() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_create()
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        handler
            .expect_can_handle()
            .returning(|_| Box::pin(future::ready(Ok(true))));

        handler.expect_on_prepare().returning(|_, _| {
            Box::pin(future::ready(Err(HandlerError::Generic(
                "Handler error".to_string().into(),
            ))))
        });

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .prepare("participant", "control-plane", prepare_message())
            .await;

        assert!(matches!(
            response,
            Err(SdkError::Handler(HandlerError::Generic(_)))
        ));
    }

    #[tokio::test]
    async fn prepare_handler_not_supported() {
        let (ctx, repo, mut handler) = context();

        handler
            .expect_can_handle()
            .returning(|_| Box::pin(future::ready(Ok(false))));

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .prepare("participant", "control-plane", prepare_message())
            .await;

        assert!(matches!(
            response,
            Err(SdkError::Handler(HandlerError::NotSupported(_)))
        ));
    }
}

mod start {

    use std::future;

    use crate::{
        core::{
            db::tx::MockTransaction,
            error::{DbError, HandlerError},
            model::{data_flow::DataFlowState, messages::DataFlowStatusMessage},
        },
        error::SdkError,
        sdk::DataPlaneSdk,
        sdk_test::{context, start_message},
    };

    #[tokio::test]
    async fn start() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_create()
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        handler
            .expect_can_handle()
            .returning(|_| Box::pin(future::ready(Ok(true))));

        handler.expect_on_start().returning(|_, _| {
            Box::pin(future::ready(Ok(DataFlowStatusMessage::builder()
                .data_flow_id("flow-id")
                .state(DataFlowState::Started)
                .build())))
        });

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .start("participant", "control-plane", start_message())
            .await
            .unwrap();

        assert!(response.data_address.is_none());
    }

    #[tokio::test]
    async fn start_begin_fails() {
        let (mut ctx, repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            Box::pin(future::ready(Err(DbError::Generic(
                "Begin failed".to_string().into(),
            ))))
        });

        handler
            .expect_can_handle()
            .returning(|_| Box::pin(future::ready(Ok(true))));

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .start("participant", "control-plane", start_message())
            .await;

        assert!(matches!(response, Err(SdkError::Repo(DbError::Generic(_)))));
    }

    #[tokio::test]
    async fn start_create_fails() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin()
            .returning(|| Box::pin(future::ready(Ok(MockTransaction::new()))));

        repo.expect_create().returning(|_, _| {
            Box::pin(future::ready(Err(DbError::AlreadyExists(
                "Data flow already exists".to_string(),
            ))))
        });

        handler.expect_on_start().returning(|_, _| {
            Box::pin(future::ready(Ok(DataFlowStatusMessage::builder()
                .data_flow_id("flow-id")
                .state(DataFlowState::Started)
                .build())))
        });

        handler
            .expect_can_handle()
            .returning(|_| Box::pin(future::ready(Ok(true))));

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .start("participant", "control-plane", start_message())
            .await;

        assert!(matches!(
            response,
            Err(SdkError::Repo(DbError::AlreadyExists(_)))
        ));
    }

    #[tokio::test]
    async fn start_handler_fails() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_create()
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        handler
            .expect_can_handle()
            .returning(|_| Box::pin(future::ready(Ok(true))));

        handler.expect_on_start().returning(|_, _| {
            Box::pin(future::ready(Err(HandlerError::Generic(
                "Handler error".to_string().into(),
            ))))
        });

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .start("participant", "control-plane", start_message())
            .await;

        assert!(matches!(
            response,
            Err(SdkError::Handler(HandlerError::Generic(_)))
        ));
    }

    #[tokio::test]
    async fn start_handler_not_supported() {
        let (ctx, repo, mut handler) = context();

        handler
            .expect_can_handle()
            .returning(|_| Box::pin(future::ready(Ok(false))));

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .start("participant", "control-plane", start_message())
            .await;

        assert!(matches!(
            response,
            Err(SdkError::Handler(HandlerError::NotSupported(_)))
        ));
    }
}

mod terminate {
    use std::future;

    use crate::{
        core::{db::tx::MockTransaction, error::DbError},
        sdk::DataPlaneSdk,
        sdk_test::{context, flow},
    };

    #[tokio::test]
    async fn terminate() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id()
            .returning(|_, _, _| Box::pin(future::ready(Ok(Some(flow())))));

        repo.expect_update()
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        handler
            .expect_can_handle()
            .returning(|_| Box::pin(future::ready(Ok(true))));

        handler
            .expect_on_terminate()
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk.terminate("participant", "flow_id", None).await;

        assert!(response.is_ok());
    }

    #[tokio::test]
    async fn terminate_not_found() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id()
            .returning(|_, _, _| Box::pin(future::ready(Ok(None))));

        handler
            .expect_can_handle()
            .returning(|_| Box::pin(future::ready(Ok(true))));

        handler.expect_on_terminate().times(0);

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk.terminate("participant", "flow_id", None).await;

        assert!(matches!(
            response,
            Err(crate::error::SdkError::Repo(DbError::NotFound(_)))
        ));
    }
}

mod suspend {
    use std::future;

    use crate::{
        core::{db::tx::MockTransaction, error::DbError},
        sdk::DataPlaneSdk,
        sdk_test::{context, flow},
    };

    #[tokio::test]
    async fn suspend() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id()
            .returning(|_, _, _| Box::pin(future::ready(Ok(Some(flow())))));

        repo.expect_update()
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        handler
            .expect_can_handle()
            .returning(|_| Box::pin(future::ready(Ok(true))));

        handler
            .expect_on_suspend()
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk.suspend("participant", "flow_id", None).await;

        assert!(response.is_ok());
    }

    #[tokio::test]
    async fn suspend_not_found() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id()
            .returning(|_, _, _| Box::pin(future::ready(Ok(None))));

        handler
            .expect_can_handle()
            .returning(|_| Box::pin(future::ready(Ok(true))));

        handler.expect_on_suspend().times(0);

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk.suspend("participant", "flow_id", None).await;

        assert!(matches!(
            response,
            Err(crate::error::SdkError::Repo(DbError::NotFound(_)))
        ));
    }
}

mod started {
    use std::future;

    use crate::{
        core::{
            db::tx::MockTransaction,
            error::DbError,
            model::{
                data_flow::{DataFlowState, DataFlowType},
                messages::DataFlowStartedNotificationMessage,
            },
        },
        error::SdkError,
        sdk::DataPlaneSdk,
        sdk_test::{context, flow},
    };

    fn started_message() -> DataFlowStartedNotificationMessage {
        DataFlowStartedNotificationMessage::builder().build()
    }

    #[tokio::test]
    async fn started() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id()
            .returning(|_, _, _| Box::pin(future::ready(Ok(Some(flow())))));

        repo.expect_update()
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        handler
            .expect_on_started()
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .started("participant", "flow_id", started_message())
            .await;

        assert!(response.is_ok());
    }

    #[tokio::test]
    async fn started_not_found() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id()
            .returning(|_, _, _| Box::pin(future::ready(Ok(None))));

        handler.expect_on_started().times(0);

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .started("participant", "flow_id", started_message())
            .await;

        assert!(matches!(
            response,
            Err(crate::error::SdkError::Repo(DbError::NotFound(_)))
        ));
    }

    /// The handler must not run for a flow that cannot receive a started notification: its side
    /// effects are not covered by the transaction that is rolled back.
    #[tokio::test]
    async fn started_invalid_state_does_not_call_handler() {
        for state in [
            DataFlowState::Initiating,
            DataFlowState::Preparing,
            DataFlowState::Starting,
            DataFlowState::Suspended,
            DataFlowState::Completed,
            DataFlowState::Terminated,
        ] {
            let (mut ctx, mut repo, mut handler) = context();

            ctx.expect_begin()
                .returning(|| Box::pin(future::ready(Ok(MockTransaction::new()))));

            let fetched_state = state.clone();
            repo.expect_fetch_by_id().returning(move |_, _, _| {
                let mut f = flow();
                f.state = fetched_state.clone();
                Box::pin(future::ready(Ok(Some(f))))
            });
            repo.expect_update().times(0);

            handler.expect_on_started().times(0);

            let sdk =
                DataPlaneSdk::builder(ctx)
                    .with_repo(repo)
                    .with_control_plane_repo(
                        crate::core::db::control_plane::MockControlPlaneRepo::new(),
                    )
                    .with_handler(handler)
                    .build()
                    .unwrap();

            let response = sdk
                .started("participant", "flow_id", started_message())
                .await;

            assert!(
                matches!(response, Err(SdkError::Transition(_))),
                "started from {state:?} must be rejected, got {response:?}"
            );
        }
    }

    #[tokio::test]
    async fn started_from_prepared() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id().returning(|_, _, _| {
            let mut f = flow();
            f.kind = DataFlowType::Consumer;
            f.state = DataFlowState::Prepared;
            Box::pin(future::ready(Ok(Some(f))))
        });

        repo.expect_update()
            .withf(|_, f| f.state == DataFlowState::Started)
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        handler
            .expect_on_started()
            .times(1)
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .started("participant", "flow_id", started_message())
            .await;

        assert!(response.is_ok(), "{response:?}");
    }
}

mod completed {
    use std::future;

    use crate::{
        core::{db::tx::MockTransaction, error::DbError},
        sdk::DataPlaneSdk,
        sdk_test::{context, flow},
    };

    #[tokio::test]
    async fn completed() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id()
            .returning(|_, _, _| Box::pin(future::ready(Ok(Some(flow())))));

        repo.expect_update()
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        handler
            .expect_on_completed()
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk.completed("participant", "flow_id").await;

        assert!(response.is_ok());
    }

    #[tokio::test]
    async fn completed_not_found() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id()
            .returning(|_, _, _| Box::pin(future::ready(Ok(None))));

        handler.expect_on_completed().times(0);

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk.completed("participant", "flow_id").await;

        assert!(matches!(
            response,
            Err(crate::error::SdkError::Repo(DbError::NotFound(_)))
        ));
    }
}

mod resume {
    use std::future;

    use crate::{
        core::{
            db::tx::MockTransaction,
            error::{DbError, HandlerError},
            model::{
                data_flow::DataFlowState,
                messages::{DataFlowResumeMessage, DataFlowStatusMessage},
            },
        },
        error::SdkError,
        sdk::DataPlaneSdk,
        sdk_test::{context, flow},
    };

    fn resume_message() -> DataFlowResumeMessage {
        DataFlowResumeMessage::builder().build()
    }

    #[tokio::test]
    async fn resume() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id().returning(|_, _, _| {
            let mut f = flow();
            f.state = DataFlowState::Suspended;
            Box::pin(future::ready(Ok(Some(f))))
        });

        repo.expect_update()
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        handler.expect_on_resume().returning(|_, _| {
            Box::pin(future::ready(Ok(DataFlowStatusMessage::builder()
                .data_flow_id("flow-id")
                .state(DataFlowState::Started)
                .build())))
        });

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .resume("participant", "flow_id", resume_message())
            .await
            .unwrap();

        assert!(matches!(response.state, DataFlowState::Started));
    }

    #[tokio::test]
    async fn resume_not_found() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id()
            .returning(|_, _, _| Box::pin(future::ready(Ok(None))));

        handler.expect_on_resume().times(0);

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk.resume("participant", "flow_id", resume_message()).await;

        assert!(matches!(
            response,
            Err(crate::error::SdkError::Repo(DbError::NotFound(_)))
        ));
    }

    /// The handler must not run for a flow that cannot be resumed: its side effects are not
    /// covered by the transaction that is rolled back.
    #[tokio::test]
    async fn resume_invalid_state_does_not_call_handler() {
        for state in [
            DataFlowState::Initiating,
            DataFlowState::Preparing,
            DataFlowState::Prepared,
            DataFlowState::Starting,
            DataFlowState::Completed,
            DataFlowState::Terminated,
        ] {
            let (mut ctx, mut repo, mut handler) = context();

            ctx.expect_begin()
                .returning(|| Box::pin(future::ready(Ok(MockTransaction::new()))));

            let fetched_state = state.clone();
            repo.expect_fetch_by_id().returning(move |_, _, _| {
                let mut f = flow();
                f.state = fetched_state.clone();
                Box::pin(future::ready(Ok(Some(f))))
            });
            repo.expect_update().times(0);

            handler.expect_on_resume().times(0);

            let sdk =
                DataPlaneSdk::builder(ctx)
                    .with_repo(repo)
                    .with_control_plane_repo(
                        crate::core::db::control_plane::MockControlPlaneRepo::new(),
                    )
                    .with_handler(handler)
                    .build()
                    .unwrap();

            let response = sdk.resume("participant", "flow_id", resume_message()).await;

            assert!(
                matches!(response, Err(SdkError::Transition(_))),
                "resume from {state:?} must be rejected, got {response:?}"
            );
        }
    }

    /// A retried resume on a flow that is already STARTED reaches the handler.
    #[tokio::test]
    async fn resume_already_started() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id()
            .returning(|_, _, _| Box::pin(future::ready(Ok(Some(flow())))));

        repo.expect_update()
            .returning(|_, _| Box::pin(future::ready(Ok(()))));

        handler.expect_on_resume().times(1).returning(|_, _| {
            Box::pin(future::ready(Ok(DataFlowStatusMessage::builder()
                .data_flow_id("flow-id")
                .state(DataFlowState::Started)
                .build())))
        });

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk
            .resume("participant", "flow_id", resume_message())
            .await
            .unwrap();

        assert!(matches!(response.state, DataFlowState::Started));
    }

    /// Resume is synchronous: a handler answering anything but STARTED is rejected and the flow
    /// is not updated.
    #[tokio::test]
    async fn resume_handler_not_started_is_rejected() {
        let (mut ctx, mut repo, mut handler) = context();

        ctx.expect_begin()
            .returning(|| Box::pin(future::ready(Ok(MockTransaction::new()))));

        repo.expect_fetch_by_id().returning(|_, _, _| {
            let mut f = flow();
            f.state = DataFlowState::Suspended;
            Box::pin(future::ready(Ok(Some(f))))
        });
        repo.expect_update().times(0);

        handler.expect_on_resume().returning(|_, _| {
            Box::pin(future::ready(Ok(DataFlowStatusMessage::builder()
                .data_flow_id("flow-id")
                .state(DataFlowState::Starting)
                .build())))
        });

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk.resume("participant", "flow_id", resume_message()).await;

        assert!(
            matches!(
                response,
                Err(SdkError::Handler(HandlerError::NotSupported(_)))
            ),
            "{response:?}"
        );
    }
}

mod status {
    use std::future;

    use crate::{
        core::{db::tx::MockTransaction, error::DbError, model::data_flow::DataFlowState},
        sdk::DataPlaneSdk,
        sdk_test::{context, flow},
    };

    #[tokio::test]
    async fn status() {
        let (mut ctx, mut repo, handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id()
            .returning(|_, _, _| Box::pin(future::ready(Ok(Some(flow())))));

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk.status("participant", "flow_id").await.unwrap();

        assert_eq!(response.data_flow_id, "flow-id");
        assert!(matches!(response.state, DataFlowState::Started));
    }

    #[tokio::test]
    async fn status_not_found() {
        let (mut ctx, mut repo, handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id()
            .returning(|_, _, _| Box::pin(future::ready(Ok(None))));

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk.status("participant", "flow_id").await;

        assert!(matches!(
            response,
            Err(crate::error::SdkError::Repo(DbError::NotFound(_)))
        ));
    }
}

mod notify {
    use std::{
        future,
        sync::{Arc, Mutex},
    };

    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{body_string_contains, header, method, path},
    };

    use crate::{
        core::{
            db::{
                control_plane::MockControlPlaneRepo,
                tx::{MockTransaction, MockTransactionalContext},
            },
            error::DbError,
            model::{
                control_plane::ControlPlane,
                data_flow::{DataFlow, DataFlowState},
            },
            notification::{InterceptorError, NotificationContext, NotificationInterceptor},
        },
        error::SdkError,
        sdk::{DataPlaneSdk, DataPlaneSdkBuilder},
        sdk_test::{context, flow},
    };

    fn flow_with(state: DataFlowState) -> DataFlow {
        let mut f = flow();
        f.state = state;
        f
    }

    /// Configures the mock context so that `begin`/`commit` succeed,
    /// `fetch_by_id` returns the supplied flow, and the referenced control
    /// plane resolves to `url` (the mock notification server).
    fn with_flow(f: DataFlow, url: &str) -> DataPlaneSdk<MockTransactionalContext> {
        builder_with_flow(f, url, true).build().unwrap()
    }

    /// Like [`with_flow`], but returns the builder so more can be configured.
    /// When `may_persist` is false, the flow must not be updated or committed.
    fn builder_with_flow(
        f: DataFlow,
        url: &str,
        may_persist: bool,
    ) -> DataPlaneSdkBuilder<MockTransactionalContext> {
        let (mut ctx, mut repo, handler) = context();
        let mut cp_repo = MockControlPlaneRepo::new();
        ctx.expect_begin().returning(move || {
            let mut tx = MockTransaction::new();
            let commit = tx.expect_commit();
            if !may_persist {
                commit.never();
            }
            commit.returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        let control_plane_id = f.control_plane_id.clone();
        repo.expect_fetch_by_id()
            .returning(move |_, _, _| Box::pin(future::ready(Ok(Some(f.clone())))));

        let update = repo.expect_update();
        if !may_persist {
            update.never();
        }
        update.returning(|_, _| Box::pin(future::ready(Ok(()))));

        let url = url.to_string();
        cp_repo.expect_fetch_by_id().returning(move |_, _| {
            let cp = ControlPlane::builder()
                .id(control_plane_id.clone())
                .url(url.clone())
                .build();
            Box::pin(future::ready(Ok(Some(cp))))
        });

        DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(cp_repo)
            .with_handler(handler)
    }

    /// Adds an `Authorization` header derived from the target control plane and
    /// records what it was called with.
    #[derive(Default)]
    struct TokenInterceptor {
        calls: Arc<Mutex<Vec<(String, String, String)>>>,
    }

    #[async_trait::async_trait]
    impl NotificationInterceptor for TokenInterceptor {
        async fn intercept(
            &self,
            ctx: NotificationContext<'_>,
            request: reqwest::RequestBuilder,
        ) -> Result<reqwest::RequestBuilder, InterceptorError> {
            self.calls.lock().unwrap().push((
                ctx.control_plane.id.clone(),
                ctx.flow.id.clone(),
                ctx.operation.to_string(),
            ));
            Ok(request.bearer_auth(format!("token-for-{}", ctx.control_plane.id)))
        }
    }

    struct FailingInterceptor;

    #[async_trait::async_trait]
    impl NotificationInterceptor for FailingInterceptor {
        async fn intercept(
            &self,
            _ctx: NotificationContext<'_>,
            _request: reqwest::RequestBuilder,
        ) -> Result<reqwest::RequestBuilder, InterceptorError> {
            Err("token broker unavailable".into())
        }
    }

    #[tokio::test]
    async fn notify_applies_interceptor() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/transfers/flow-id/dataflow/started"))
            .and(header("Authorization", "Bearer token-for-control-plane"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;

        let interceptor = TokenInterceptor::default();
        let calls = interceptor.calls.clone();
        let sdk = builder_with_flow(flow_with(DataFlowState::Started), &server.uri(), true)
            .with_notification_interceptor(interceptor)
            .build()
            .unwrap();

        let response = sdk.notify_started("participant", "flow-id", None).await;

        assert!(response.is_ok());
        assert_eq!(
            *calls.lock().unwrap(),
            vec![(
                "control-plane".to_string(),
                "flow-id".to_string(),
                "started".to_string()
            )]
        );
    }

    #[tokio::test]
    async fn notify_interceptor_error_aborts_notification() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&server)
            .await;

        let sdk = builder_with_flow(flow_with(DataFlowState::Started), &server.uri(), false)
            .with_notification_interceptor(FailingInterceptor)
            .build()
            .unwrap();

        let response = sdk.notify_started("participant", "flow-id", None).await;

        assert!(matches!(
            response,
            Err(SdkError::NotificationInterceptor(e)) if e.to_string() == "token broker unavailable"
        ));
    }

    #[tokio::test]
    async fn notify_started_posts_to_callback() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/transfers/flow-id/dataflow/started"))
            .and(body_string_contains("\"state\":\"STARTED\""))
            .and(body_string_contains("\"dataFlowId\":\"flow-id\""))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;

        let sdk = with_flow(flow_with(DataFlowState::Started), &server.uri());

        let response = sdk.notify_started("participant", "flow-id", None).await;

        assert!(response.is_ok());
    }

    #[tokio::test]
    async fn notify_prepared_posts_to_callback() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/transfers/flow-id/dataflow/prepared"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;

        let sdk = with_flow(flow_with(DataFlowState::Prepared), &server.uri());

        assert!(
            sdk.notify_prepared("participant", "flow-id", None)
                .await
                .is_ok()
        );
    }

    #[tokio::test]
    async fn notify_completed_posts_to_callback() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/transfers/flow-id/dataflow/completed"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;

        let sdk = with_flow(flow_with(DataFlowState::Completed), &server.uri());

        assert!(sdk.notify_completed("participant", "flow-id").await.is_ok());
    }

    #[tokio::test]
    async fn notify_errored_forwards_error() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/transfers/flow-id/dataflow/errored"))
            .and(body_string_contains("something broke"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;

        let sdk = with_flow(flow_with(DataFlowState::Started), &server.uri());

        let response = sdk
            .notify_errored(
                "participant",
                "flow-id",
                Some("something broke".to_string()),
            )
            .await;

        assert!(response.is_ok());
    }

    #[tokio::test]
    async fn notify_non_success_status_is_error() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(500).set_body_string("boom"))
            .mount(&server)
            .await;

        let sdk = with_flow(flow_with(DataFlowState::Started), &server.uri());

        let response = sdk.notify_started("participant", "flow-id", None).await;

        assert!(matches!(
            response,
            Err(SdkError::NotificationStatus { status: 500, .. })
        ));
    }

    #[tokio::test]
    async fn notify_not_found() {
        let (mut ctx, mut repo, handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id()
            .returning(|_, _, _| Box::pin(future::ready(Ok(None))));

        let sdk = DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(crate::core::db::control_plane::MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap();

        let response = sdk.notify_started("participant", "flow-id", None).await;

        assert!(matches!(
            response,
            Err(SdkError::Repo(DbError::NotFound(_)))
        ));
    }
}

/// Operations on an existing flow are scoped to the calling participant context: a caller that
/// knows another participant context's flow id must get `NotFound`, and the handler must not run.
mod isolation {
    use std::future;

    use crate::{
        core::{
            db::{control_plane::MockControlPlaneRepo, tx::MockTransaction},
            error::DbError,
            model::messages::{DataFlowResumeMessage, DataFlowStartedNotificationMessage},
        },
        error::SdkError,
        sdk::DataPlaneSdk,
        sdk_test::{context, flow},
    };

    const OWNER: &str = "participant-1";
    const INTRUDER: &str = "participant-2";

    /// The repo only returns the flow for its owning participant context. The handler has no
    /// expectations, so any handler callback made for the intruder fails the test.
    fn sdk() -> DataPlaneSdk<crate::core::db::tx::MockTransactionalContext> {
        let (mut ctx, mut repo, handler) = context();

        ctx.expect_begin().returning(|| {
            let mut tx = MockTransaction::new();
            tx.expect_commit()
                .returning(|| Box::pin(future::ready(Ok(()))));
            tx.expect_rollback()
                .returning(|| Box::pin(future::ready(Ok(()))));
            Box::pin(future::ready(Ok(tx)))
        });

        repo.expect_fetch_by_id().returning(|_, pc, _| {
            let found = (pc == OWNER).then(flow);
            Box::pin(future::ready(Ok(found)))
        });

        DataPlaneSdk::builder(ctx)
            .with_repo(repo)
            .with_control_plane_repo(MockControlPlaneRepo::new())
            .with_handler(handler)
            .build()
            .unwrap()
    }

    fn assert_not_found<T: std::fmt::Debug>(result: Result<T, SdkError>) {
        assert!(
            matches!(result, Err(SdkError::Repo(DbError::NotFound(..)))),
            "expected NotFound, got {:?}",
            result
        );
    }

    #[tokio::test]
    async fn status_of_other_context_flow_is_not_found() {
        assert_not_found(sdk().status(INTRUDER, "flow-id").await);
    }

    #[tokio::test]
    async fn terminate_of_other_context_flow_is_not_found() {
        assert_not_found(sdk().terminate(INTRUDER, "flow-id", None).await);
    }

    #[tokio::test]
    async fn suspend_of_other_context_flow_is_not_found() {
        assert_not_found(sdk().suspend(INTRUDER, "flow-id", None).await);
    }

    #[tokio::test]
    async fn completed_of_other_context_flow_is_not_found() {
        assert_not_found(sdk().completed(INTRUDER, "flow-id").await);
    }

    #[tokio::test]
    async fn started_of_other_context_flow_is_not_found() {
        let msg = DataFlowStartedNotificationMessage::builder().build();
        assert_not_found(sdk().started(INTRUDER, "flow-id", msg).await);
    }

    #[tokio::test]
    async fn resume_of_other_context_flow_is_not_found() {
        let msg = DataFlowResumeMessage::builder().build();
        assert_not_found(sdk().resume(INTRUDER, "flow-id", msg).await);
    }

    #[tokio::test]
    async fn status_of_own_flow_is_found() {
        assert!(sdk().status(OWNER, "flow-id").await.is_ok());
    }
}

fn start_message() -> DataFlowStartMessage {
    DataFlowStartMessage::builder()
        .data_flow_id("process-id")
        .participant_id("counter-party")
        .dataset_id("dataset")
        .data_address(
            DataAddress::builder()
                .endpoint_type("Type")
                .endpoint("endpoint")
                .build(),
        )
        .agreement_id("agreement")
        .profile("transfer-type")
        .counter_party_id("counter-party")
        .dataspace_context("dataspace-context")
        .message_id("message-id")
        .build()
}

fn prepare_message() -> DataFlowPrepareMessage {
    DataFlowPrepareMessage::builder()
        .data_flow_id("process-id")
        .participant_id("counter-party")
        .dataset_id("dataset")
        .agreement_id("agreement")
        .profile("transfer-type")
        .counter_party_id("counter-party")
        .dataspace_context("dataspace-context")
        .message_id("message-id")
        .build()
}

fn flow() -> DataFlow {
    DataFlow::builder()
        .id("flow-id")
        .state(DataFlowState::Started)
        .participant_context_id("participant-1")
        .counter_party_id("counter-party")
        .data_address(
            DataAddress::builder()
                .endpoint_type("Type")
                .endpoint("endpoint")
                .build(),
        )
        .dataset_id("dataset")
        .agreement_id("agreement")
        .control_plane_id("control-plane")
        .profile("transfer-type")
        .dataspace_context("dataspace-context")
        .labels(vec![])
        .participant_id("participant")
        .kind(DataFlowType::Provider)
        .build()
}

fn context() -> (
    MockTransactionalContext,
    MockDataFlowRepo,
    MockDataFlowHandler,
) {
    (
        MockTransactionalContext::new(),
        MockDataFlowRepo::new(),
        MockDataFlowHandler::new(),
    )
}
