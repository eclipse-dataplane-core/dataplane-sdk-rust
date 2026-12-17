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

use super::model::{control_plane::ControlPlane, data_flow::DataFlow};

/// Error returned by a [`NotificationInterceptor`]. Any error type can be boxed into it.
pub type InterceptorError = Box<dyn std::error::Error + Send + Sync>;

/// What a [`NotificationInterceptor`] knows about the notification being sent.
#[non_exhaustive]
pub struct NotificationContext<'a> {
    /// The control plane the notification is sent to.
    pub control_plane: &'a ControlPlane,
    /// The data flow the notification is about, already moved to its new state.
    pub flow: &'a DataFlow,
    /// The notification operation, e.g. `prepared`, `started`, `completed` or `errored`.
    pub operation: &'a str,
}

/// Customizes the HTTP requests the SDK sends to a control plane when it notifies it
/// about a data flow (`notify_prepared`, `notify_started`, `notify_completed`,
/// `notify_errored`).
///
/// Use it to add per-request data the SDK has no opinion about, such as an
/// `Authorization` header with a token fetched or refreshed for the target control plane.
/// For a fixed header, configuring a `reqwest::Client` with default headers via
/// `DataPlaneSdkBuilder::with_client` is enough.
///
/// If `intercept` returns an error, the notification is not sent, the flow's new state
/// is not stored, and the notify call returns `SdkError::NotificationInterceptor`.
#[async_trait::async_trait]
pub trait NotificationInterceptor: Send + Sync {
    async fn intercept(
        &self,
        ctx: NotificationContext<'_>,
        request: reqwest::RequestBuilder,
    ) -> Result<reqwest::RequestBuilder, InterceptorError>;
}
